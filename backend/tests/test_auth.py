import pytest
import uvicorn
from fastapi.testclient import TestClient
from pydantic import ValidationError

import app.__main__ as cli
from app.config import DEFAULT_PORT, LOOPBACK_HOST, Settings, load_settings
from app.main import create_app

TOKEN = "token-de-sessao-teste"  # noqa: S105
OTHER_TOKEN = "outro-token-qualquer"  # noqa: S105
DETECT_URL = "/v1/detect/text"
DETECT_BODY = {"text": "Texto de teste para autenticação."}


@pytest.fixture(autouse=True)
def _clean_env(monkeypatch: pytest.MonkeyPatch) -> None:
    for name in ("AIDT_TOKEN", "AIDT_PORT", "AIDT_HOST"):
        monkeypatch.delenv(name, raising=False)


def _client(headers: dict[str, str] | None = None) -> TestClient:
    return TestClient(create_app(TOKEN), headers=headers)


# Endpoints protegidos por token.


def test_detect_without_token_returns_401_problem_json() -> None:
    response = _client().post(DETECT_URL, json=DETECT_BODY)

    assert response.status_code == 401
    assert response.headers["content-type"].startswith("application/problem+json")
    body = response.json()
    assert body["status"] == 401
    assert body["type"].endswith("/unauthorized")
    assert body["title"]
    assert body["detail"]


def test_detect_with_wrong_token_returns_401() -> None:
    client = _client({"Authorization": f"Bearer {OTHER_TOKEN}"})

    response = client.post(DETECT_URL, json=DETECT_BODY)

    assert response.status_code == 401
    assert response.json()["status"] == 401


def test_detect_with_token_prefix_only_returns_401() -> None:
    client = _client({"Authorization": TOKEN[:5]})

    response = client.post(DETECT_URL, json=DETECT_BODY)

    assert response.status_code == 401


def test_detect_with_other_scheme_returns_401() -> None:
    client = _client({"Authorization": f"Basic {TOKEN}"})

    response = client.post(DETECT_URL, json=DETECT_BODY)

    assert response.status_code == 401


def test_detect_with_empty_bearer_returns_401() -> None:
    client = _client({"Authorization": "Bearer "})

    response = client.post(DETECT_URL, json=DETECT_BODY)

    assert response.status_code == 401


def test_detect_with_bare_token_without_scheme_returns_401() -> None:
    client = _client({"Authorization": TOKEN})

    response = client.post(DETECT_URL, json=DETECT_BODY)

    assert response.status_code == 401


def test_detect_with_correct_token_returns_200() -> None:
    client = _client({"Authorization": f"Bearer {TOKEN}"})

    response = client.post(DETECT_URL, json=DETECT_BODY)

    assert response.status_code == 200
    assert response.json()["media_type"] == "text"


def test_bearer_scheme_is_case_insensitive() -> None:
    client = _client({"Authorization": f"bearer {TOKEN}"})

    response = client.post(DETECT_URL, json=DETECT_BODY)

    assert response.status_code == 200


def test_401_response_does_not_echo_token() -> None:
    client = _client({"Authorization": f"Bearer {OTHER_TOKEN}"})

    response = client.post(DETECT_URL, json=DETECT_BODY)

    assert OTHER_TOKEN not in response.text
    assert TOKEN not in response.text


def test_health_is_open_without_token() -> None:
    response = _client().get("/v1/health")

    assert response.status_code == 200
    assert response.json() == {"status": "ok"}


# Configuração: token obrigatório e host fixo em 127.0.0.1.


def test_settings_require_token() -> None:
    with pytest.raises(ValidationError):
        Settings()  # type: ignore[call-arg]


def test_settings_reject_blank_token() -> None:
    with pytest.raises(ValidationError):
        Settings(AIDT_TOKEN="   ")  # type: ignore[call-arg] # noqa: S106


def test_settings_reject_host_other_than_loopback() -> None:
    with pytest.raises(ValidationError):
        Settings(AIDT_TOKEN=TOKEN, AIDT_HOST="0.0.0.0")  # type: ignore[call-arg] # noqa: S104


def test_settings_reject_non_loopback_ipv4_and_ipv6() -> None:
    for host in ("192.168.0.10", "::", "localhost"):
        with pytest.raises(ValidationError):
            Settings(AIDT_TOKEN=TOKEN, AIDT_HOST=host)  # type: ignore[call-arg]


def test_settings_accept_loopback_host() -> None:
    settings = Settings(AIDT_TOKEN=TOKEN, AIDT_HOST=LOOPBACK_HOST)  # type: ignore[call-arg]

    assert settings.host == "127.0.0.1"


def test_settings_default_host_and_port() -> None:
    settings = Settings(AIDT_TOKEN=TOKEN)  # type: ignore[call-arg]

    assert settings.host == LOOPBACK_HOST
    assert settings.port == DEFAULT_PORT


def test_settings_reject_invalid_port() -> None:
    for port in ("0", "65536", "abc"):
        with pytest.raises(ValidationError):
            Settings(AIDT_TOKEN=TOKEN, AIDT_PORT=port)  # type: ignore[call-arg]


def test_load_settings_reads_environment(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("AIDT_TOKEN", TOKEN)
    monkeypatch.setenv("AIDT_PORT", "9123")

    settings = load_settings()

    assert settings.token.get_secret_value() == TOKEN
    assert settings.port == 9123
    assert settings.host == LOOPBACK_HOST


def test_load_settings_fails_without_token() -> None:
    with pytest.raises(ValidationError):
        load_settings()


def test_token_is_not_shown_in_repr() -> None:
    settings = Settings(AIDT_TOKEN=TOKEN)  # type: ignore[call-arg]

    assert TOKEN not in repr(settings)
    assert TOKEN not in str(settings)


# Ponto de entrada `python -m app`.


def test_main_refuses_to_start_without_token(
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    calls: list[object] = []
    monkeypatch.setattr(uvicorn, "run", lambda *args, **kwargs: calls.append(args))

    code = cli.main()

    assert code == 1
    assert calls == []
    assert "AIDT_TOKEN" in capsys.readouterr().err


def test_main_refuses_non_loopback_host(
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    calls: list[object] = []
    monkeypatch.setattr(uvicorn, "run", lambda *args, **kwargs: calls.append(args))
    monkeypatch.setenv("AIDT_TOKEN", TOKEN)
    monkeypatch.setenv("AIDT_HOST", "0.0.0.0")  # noqa: S104

    code = cli.main()

    assert code == 1
    assert calls == []
    err = capsys.readouterr().err
    assert "AIDT_HOST" in err
    assert TOKEN not in err


def test_main_binds_loopback_with_configured_port(monkeypatch: pytest.MonkeyPatch) -> None:
    captured: dict[str, object] = {}

    def fake_run(app: object, **kwargs: object) -> None:
        captured["app"] = app
        captured.update(kwargs)

    monkeypatch.setattr(uvicorn, "run", fake_run)
    monkeypatch.setenv("AIDT_TOKEN", TOKEN)
    monkeypatch.setenv("AIDT_PORT", "8800")

    code = cli.main()

    assert code == 0
    assert captured["host"] == "127.0.0.1"
    assert captured["port"] == 8800
    assert captured["app"] is not None
