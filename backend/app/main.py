"""Aplicação FastAPI do serviço local.

Escuta só em 127.0.0.1 (ver F1-T02). Nenhum conteúdo do usuário é processado aqui ainda.
"""

from fastapi import APIRouter, FastAPI

router = APIRouter(prefix="/v1")


@router.get("/health")
def health() -> dict[str, str]:
    """Indica que o serviço está no ar. Não exige token (ver api-conventions)."""
    return {"status": "ok"}


def create_app() -> FastAPI:
    """Cria a aplicação com as rotas registradas."""
    app = FastAPI(title="ai-detector-tray", version="0.1.0")
    app.include_router(router)
    return app


app = create_app()
