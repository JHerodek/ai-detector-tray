from fastapi.testclient import TestClient
from pydantic import ValidationError

from app.detectors.base import Detector
from app.detectors.stub import DISCLAIMER, STUB_MODEL_ID, interval_around, score_from_text
from app.main import create_app
from app.routes.detect import MAX_TEXT_CHARS, get_text_detector
from app.schemas import DetectionResult, Interval

URL = "/v1/detect/text"


TOKEN = "token-de-teste"  # noqa: S105
AUTH = {"Authorization": f"Bearer {TOKEN}"}


def _client() -> TestClient:
    return TestClient(create_app(TOKEN), headers=AUTH)


def test_detect_text_returns_200_with_valid_interval() -> None:
    response = _client().post(URL, json={"text": "Olá, este é um texto de teste."})

    assert response.status_code == 200
    body = response.json()
    assert body["interval"]["low"] <= body["score"] <= body["interval"]["high"]
    assert 0.0 <= body["score"] <= 1.0
    assert 0.0 <= body["interval"]["low"] <= body["interval"]["high"] <= 1.0
    assert body["method"] == "stub"
    assert body["model_id"] == STUB_MODEL_ID
    assert body["media_type"] == "text"
    assert body["disclaimer"] == DISCLAIMER
    assert "language" not in body


def test_detect_text_is_deterministic() -> None:
    client = _client()

    first = client.post(URL, json={"text": "mesmo texto"}).json()
    second = client.post(URL, json={"text": "mesmo texto"}).json()

    assert first == second


def test_detect_text_score_depends_on_text() -> None:
    client = _client()

    a = client.post(URL, json={"text": "texto A"}).json()
    b = client.post(URL, json={"text": "texto B"}).json()

    assert a["score"] != b["score"]


def test_detect_text_accepts_exactly_the_limit() -> None:
    response = _client().post(URL, json={"text": "a" * MAX_TEXT_CHARS})

    assert response.status_code == 200


def test_detect_text_over_limit_returns_413_problem_json() -> None:
    response = _client().post(URL, json={"text": "a" * (MAX_TEXT_CHARS + 1)})

    assert response.status_code == 413
    assert response.headers["content-type"].startswith("application/problem+json")
    body = response.json()
    assert body["status"] == 413
    assert body["type"].endswith("/payload-too-large")
    assert body["title"]
    assert body["detail"]
    assert "aaaa" not in body["detail"]


def test_missing_text_returns_422_problem_json() -> None:
    response = _client().post(URL, json={})

    assert response.status_code == 422
    assert response.headers["content-type"].startswith("application/problem+json")
    body = response.json()
    assert body["type"].endswith("/invalid-request")
    assert body["status"] == 422
    assert body["title"] == "Requisição inválida"
    assert "text" in body["detail"]


def test_empty_text_returns_422() -> None:
    response = _client().post(URL, json={"text": ""})

    assert response.status_code == 422
    assert response.json()["status"] == 422


def test_wrong_type_returns_422_without_echoing_input() -> None:
    marcador = "conteudo-sensivel-do-usuario"
    response = _client().post(URL, json={"text": 12345, "outro": marcador})

    assert response.status_code == 422
    assert response.headers["content-type"].startswith("application/problem+json")
    assert marcador not in response.text


def test_invalid_json_body_returns_422_problem_json() -> None:
    response = _client().post(
        URL, content=b"{nao-e-json", headers={"content-type": "application/json"}
    )

    assert response.status_code == 422
    assert response.headers["content-type"].startswith("application/problem+json")


def test_unknown_field_returns_422() -> None:
    response = _client().post(URL, json={"text": "ok", "extra": 1})

    assert response.status_code == 422


def test_unknown_route_returns_problem_json_404() -> None:
    response = _client().get("/v1/inexistente")

    assert response.status_code == 404
    assert response.headers["content-type"].startswith("application/problem+json")
    body = response.json()
    assert body["type"] == "about:blank"
    assert body["status"] == 404


def test_unexpected_error_returns_500_without_stack_trace() -> None:
    class BrokenDetector:
        model_id = "broken"

        def detect_text(self, text: str) -> DetectionResult:
            raise RuntimeError("segredo interno")

    app = create_app(TOKEN)
    app.dependency_overrides[get_text_detector] = lambda: BrokenDetector()
    client = TestClient(app, headers=AUTH, raise_server_exceptions=False)

    response = client.post(URL, json={"text": "ola"})

    assert response.status_code == 500
    assert response.headers["content-type"].startswith("application/problem+json")
    assert "segredo interno" not in response.text
    assert "Traceback" not in response.text


def test_route_uses_injected_detector() -> None:
    class FakeDetector:
        model_id = "fake-model"

        def detect_text(self, text: str) -> DetectionResult:
            return DetectionResult(
                score=0.5,
                interval=Interval(low=0.4, high=0.6),
                method="model",
                model_id=self.model_id,
                media_type="text",
                language="pt",
                disclaimer=DISCLAIMER,
            )

    fake: Detector = FakeDetector()
    app = create_app(TOKEN)
    app.dependency_overrides[get_text_detector] = lambda: fake
    client = TestClient(app, headers=AUTH)

    body = client.post(URL, json={"text": "ola"}).json()

    assert body["model_id"] == "fake-model"
    assert body["method"] == "model"
    assert body["language"] == "pt"
    assert body["interval"] == {"low": 0.4, "high": 0.6}


def test_interval_is_clamped_to_unit_range() -> None:
    low_edge = interval_around(0.0)
    high_edge = interval_around(1.0)

    assert low_edge.low == 0.0
    assert low_edge.high == 0.15
    assert high_edge.low == 0.85
    assert high_edge.high == 1.0


def test_score_from_text_is_in_unit_range() -> None:
    for text in ["", "a", "ação", "\ud800"]:
        score = score_from_text(text)
        assert 0.0 <= score <= 1.0


def test_detection_result_rejects_score_outside_interval() -> None:
    try:
        DetectionResult(
            score=0.9,
            interval=Interval(low=0.1, high=0.2),
            method="stub",
            model_id="x",
            media_type="text",
            disclaimer=DISCLAIMER,
        )
    except ValidationError:
        return
    raise AssertionError("score fora do intervalo deveria falhar")


def test_interval_rejects_low_above_high() -> None:
    try:
        Interval(low=0.7, high=0.3)
    except ValidationError:
        return
    raise AssertionError("low > high deveria falhar")
