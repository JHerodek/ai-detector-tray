# Serviço local (backend)

Serviço FastAPI que roda no PC do dono, iniciado pelo app de bandeja. Ver `../CLAUDE.md` e `../.claude/rules/api-conventions.md`.

## Comandos

Requer [uv](https://docs.astral.sh/uv/).

```powershell
uv sync
uv run pytest --cov=app --cov-fail-under=80
uv run ruff check .
uv run ruff format --check .
uv run mypy app
```

Rodar em desenvolvimento (sem o app):

```powershell
$env:AIDT_PORT = "8765"; $env:AIDT_TOKEN = "dev"; uv run python -m app
```

Nesta etapa (F0-T01) ainda não existe `python -m app`; ele chega em F1-T02. Por enquanto, o servidor de desenvolvimento sobe com:

```powershell
uv run uvicorn app.main:app --host 127.0.0.1 --port 8765
```

## Estrutura

- `app/main.py`: aplicação FastAPI e `GET /v1/health`.
- `tests/`: pytest, espelhando `app/`.
