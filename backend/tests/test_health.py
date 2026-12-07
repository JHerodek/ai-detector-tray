from fastapi.testclient import TestClient

from app.main import create_app

TOKEN = "token-de-teste"  # noqa: S105


def test_health_returns_ok() -> None:
    client = TestClient(create_app(TOKEN))

    response = client.get("/v1/health")

    assert response.status_code == 200
    assert response.json() == {"status": "ok"}


def test_unknown_route_returns_404() -> None:
    client = TestClient(create_app(TOKEN))

    response = client.get("/v1/inexistente")

    assert response.status_code == 404
