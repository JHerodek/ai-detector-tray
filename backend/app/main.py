"""Aplicação FastAPI do serviço local.

Escuta só em 127.0.0.1 (ver F1-T02). O texto recebido é processado em memória e descartado.
"""

from fastapi import APIRouter, Depends, FastAPI

from app.auth import require_bearer_token
from app.errors import register_error_handlers
from app.routes.detect import router as detect_router

router = APIRouter(prefix="/v1")


@router.get("/health")
def health() -> dict[str, str]:
    """Indica que o serviço está no ar. Não exige token (ver api-conventions)."""
    return {"status": "ok"}


def create_app(token: str) -> FastAPI:
    """Cria a aplicação. `token` é o `AIDT_TOKEN` da sessão; `/v1/detect/*` o exige."""
    app = FastAPI(title="ai-detector-tray", version="0.1.0")
    app.include_router(router)
    app.include_router(
        detect_router,
        dependencies=[Depends(require_bearer_token(token))],
    )
    register_error_handlers(app)
    return app
