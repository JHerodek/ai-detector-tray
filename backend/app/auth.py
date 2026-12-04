"""Autenticação por token de sessão (F1-T02).

`/v1/detect/*` exige `Authorization: Bearer <AIDT_TOKEN>`. `/v1/health` fica aberto.
A comparação é em tempo constante (`hmac.compare_digest`). O token nunca aparece em erro ou log.
"""

import hmac
from collections.abc import Callable
from typing import Annotated

from fastapi import Header

from app.errors import ProblemError

BEARER_SCHEME = "Bearer"


def _unauthorized() -> ProblemError:
    return ProblemError(
        401,
        "unauthorized",
        "Não autorizado",
        "Token ausente ou inválido.",
    )


def require_bearer_token(expected: str) -> Callable[[str | None], None]:
    """Cria a dependência que exige o token da sessão em `Authorization: Bearer`."""
    expected_bytes = expected.encode("utf-8")

    def _check(
        authorization: Annotated[str | None, Header()] = None,
    ) -> None:
        if authorization is None:
            raise _unauthorized()
        scheme, _, presented = authorization.partition(" ")
        if scheme.lower() != BEARER_SCHEME.lower() or not presented:
            raise _unauthorized()
        if not hmac.compare_digest(presented.encode("utf-8"), expected_bytes):
            raise _unauthorized()

    return _check
