"""Erros em `application/problem+json` (RFC 9457).

Nunca devolve stack trace nem ecoa o conteúdo enviado pelo usuário (texto, bytes, caminho).
"""

from http import HTTPStatus
from typing import Any

from fastapi import FastAPI, Request
from fastapi.exceptions import RequestValidationError
from fastapi.responses import JSONResponse
from starlette.exceptions import HTTPException as StarletteHTTPException

PROBLEM_MEDIA_TYPE = "application/problem+json"
PROBLEM_BASE_URI = "https://ai-detector-tray.invalid/problems/"
ABOUT_BLANK = "about:blank"


class ProblemError(Exception):
    """Erro de domínio que vira um problem+json com `type` próprio."""

    def __init__(self, status: int, slug: str, title: str, detail: str) -> None:
        super().__init__(title)
        self.status = status
        self.slug = slug
        self.title = title
        self.detail = detail


def problem_response(
    status: int,
    title: str,
    detail: str,
    type_uri: str = ABOUT_BLANK,
) -> JSONResponse:
    """Monta a resposta problem+json com os campos obrigatórios da RFC 9457."""
    body: dict[str, Any] = {
        "type": type_uri,
        "title": title,
        "status": status,
        "detail": detail,
    }
    return JSONResponse(status_code=status, content=body, media_type=PROBLEM_MEDIA_TYPE)


async def _handle_problem(_request: Request, exc: Exception) -> JSONResponse:
    if not isinstance(exc, ProblemError):  # pragma: no cover - garantido pelo registro
        raise exc
    return problem_response(
        exc.status,
        exc.title,
        exc.detail,
        type_uri=PROBLEM_BASE_URI + exc.slug,
    )


async def _handle_validation(_request: Request, exc: Exception) -> JSONResponse:
    if not isinstance(exc, RequestValidationError):  # pragma: no cover
        raise exc
    # Só nome do campo e mensagem do Pydantic; o valor enviado nunca entra no detail.
    parts = [f"{'.'.join(str(item) for item in err['loc'])}: {err['msg']}" for err in exc.errors()]
    return problem_response(
        HTTPStatus.UNPROCESSABLE_ENTITY,
        "Requisição inválida",
        "; ".join(parts),
        type_uri=PROBLEM_BASE_URI + "invalid-request",
    )


async def _handle_http(_request: Request, exc: Exception) -> JSONResponse:
    if not isinstance(exc, StarletteHTTPException):  # pragma: no cover
        raise exc
    try:
        title = HTTPStatus(exc.status_code).phrase
    except ValueError:  # pragma: no cover - status fora do catálogo do HTTP
        title = "Erro"
    return problem_response(exc.status_code, title, str(exc.detail))


async def _handle_unexpected(_request: Request, _exc: Exception) -> JSONResponse:
    # O traceback fica só no log do servidor; a resposta não traz detalhes internos.
    return problem_response(
        HTTPStatus.INTERNAL_SERVER_ERROR,
        "Erro interno",
        "Falha inesperada no serviço.",
    )


def register_error_handlers(app: FastAPI) -> None:
    """Registra os handlers que transformam erros em problem+json."""
    app.add_exception_handler(ProblemError, _handle_problem)
    app.add_exception_handler(RequestValidationError, _handle_validation)
    app.add_exception_handler(StarletteHTTPException, _handle_http)
    app.add_exception_handler(Exception, _handle_unexpected)
