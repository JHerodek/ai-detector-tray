# ai-detector-tray

App para Windows 10/11 que inicia junto com o sistema, fica na bandeja e mostra a porcentagem **estimada** de um texto, imagem ou vídeo ter sido gerado por IA. O conteúdo chega por menu de contexto do Explorer, por arrastar arquivo ou por atalho global (copia a seleção atual). A detecção é híbrida: primeiro checa metadados de procedência C2PA no próprio app; sem procedência, consulta o backend próprio, que roda modelos open-weights na AWS. App público e distribuído; sem cobrança no MVP.

## Stack

- **Desktop:** Tauri 2. Núcleo em Rust (`apps/desktop/src-tauri/`), UI em TypeScript + React + Vite (`apps/desktop/src/`).
- **Backend:** Python + FastAPI, gerenciado com `uv` (`backend/`). Imagem Docker.
- **Infra:** AWS com CDK em Python (`infra/`). Texto e imagem em ECS Fargate (CPU), vídeo em SageMaker Async; Cognito para contas; DynamoDB para rate limit; S3 só para amostras doadas (opt-in).
- **CI:** GitHub Actions. Lint e testes em todo PR; build Windows em `windows-latest`; deploy só pelo CI após merge.

## Mapa da arquitetura

```
apps/desktop/src-tauri/   Rust: bandeja, autostart, atalho global, menu de contexto, C2PA, quadros de vídeo (FFmpeg sidecar), cliente HTTP
apps/desktop/src/         TS/React: janela de resultado e de arrastar arquivo
backend/app/              FastAPI: /v1/detect/{text,image,video}, interface Detector, adaptadores de modelo
backend/tests/            pytest
infra/                    AWS CDK (Python)
docs/                     Plano de desenvolvimento
```

## Comandos

Todos **não verificados**: o projeto ainda não tem código. Passam a valer quando F0-T01 e F0-T02 forem concluídas. Ao verificar um comando, remova a marca dele.

Backend (`cd backend`):
- Instalar: `uv sync`
- Rodar: `uv run uvicorn app.main:app --reload`
- Testar: `uv run pytest --cov=app --cov-fail-under=80`
- Lint: `uv run ruff check . && uv run ruff format --check . && uv run mypy app`

Desktop (`cd apps/desktop`):
- Instalar: `npm ci`
- Rodar: `npm run tauri dev`
- Build: `npm run tauri build`
- Testar TS: `npm test` (Vitest, cobertura mínima 80%)
- Lint TS: `npm run lint`
- Testar Rust: `cargo test --manifest-path src-tauri/Cargo.toml`
- Lint Rust: `cargo fmt --manifest-path src-tauri/Cargo.toml --check && cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
- Cobertura Rust: `cargo llvm-cov --manifest-path src-tauri/Cargo.toml --fail-under-lines 80`

## Regras invioláveis

- **A porcentagem nunca aparece sozinha.** Toda tela, tooltip ou notificação mostra a faixa de incerteza e a palavra "estimativa". Um score sem faixa é bug.
- Segredos (tokens, chaves AWS, certificado de assinatura) só em variáveis de ambiente ou no cofre do sistema. Nunca em arquivo versionado.
- Conteúdo do usuário não é retido nem logado; só com opt-in de doação (D-06). Vídeo inteiro nunca sai do PC: só quadros (D-07).
- O Claude nunca faz deploy, merge de PR, force push nem push na `main`. Deploy é só pelo CI após merge.
- A API segue `rules/api-conventions.md`; mudança de contrato atualiza juntos o backend e os tipos do desktop no mesmo PR.
- Licença de todo modelo open-weights é conferida e registrada antes de entrar no código (risco: uso comercial proibido).
- Commits em Conventional Commits; branches `feat/<ID>-<descricao>`, `fix/<ID>-<descricao>` ou `chore/<ID>-<descricao>`.

## Ambiente

O Claude Code roda no terminal local do **Windows**. O hook `.claude/hooks/validate-bash.sh` roda via `bash` (Git Bash). Ele usa `jq` se houver e, senão, `node`.

Detalhes: `.claude/rules/code-style.md`, `.claude/rules/testing.md`, `.claude/rules/api-conventions.md`.

## Plano de desenvolvimento

O plano está em `docs/PLANO-DESENVOLVIMENTO.md`. Para executar tarefas do plano, use `/executar-plano`: ele mostra as tarefas, faz as perguntas antes de começar, cumpre uma tarefa por vez, abre um PR por tarefa e segue para a próxima. Ao concluir qualquer tarefa do plano, marque-a `- [x]`.
