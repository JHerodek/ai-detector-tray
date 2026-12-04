"""Ponto de entrada: `python -m app`. Sobe o serviço só em 127.0.0.1 (F1-T02).

Sem `AIDT_TOKEN` válido (ou com host diferente de 127.0.0.1) o processo não inicia.
"""

import sys

import uvicorn
from pydantic import ValidationError

from app.config import load_settings
from app.main import create_app

CONFIG_ERROR_MESSAGE = (
    "Configuração inválida: defina AIDT_TOKEN (não vazio) e, se usar AIDT_PORT, um valor de "
    "1 a 65535. AIDT_HOST só aceita 127.0.0.1."
)


def main() -> int:
    """Valida a configuração e sobe o uvicorn. Retorna 1 se a configuração for inválida."""
    try:
        settings = load_settings()
    except ValidationError:
        # Não ecoa valores: o erro do Pydantic pode conter o token.
        print(CONFIG_ERROR_MESSAGE, file=sys.stderr)
        return 1
    app = create_app(settings.token.get_secret_value())
    uvicorn.run(app, host=settings.host, port=settings.port)
    return 0


if __name__ == "__main__":
    sys.exit(main())
