# ai-detector-tray

Ferramenta **pessoal**, 100% **local**, para Windows 10/11: inicia com o sistema, fica na bandeja e mostra a porcentagem **estimada** de um texto, imagem ou vídeo ter sido gerado por IA. Entradas: colar ou arrastar na janela, atalho global (copia a seleção atual) e menu de contexto do Explorer. Detecção híbrida: procedência C2PA no app (Rust); sem C2PA, um serviço Python local (sidecar) roda modelos open-weights em **CPU**. Nada de conteúdo sai do PC.

## Stack

- **Desktop:** Tauri 2. Núcleo em Rust (`apps/desktop/src-tauri/`), UI em TypeScript + React + Vite (`apps/desktop/src/`).
- **Serviço local:** Python + FastAPI, gerenciado com `uv` (`backend/`); em produção, empacotado com PyInstaller como sidecar do Tauri. Escuta só em `127.0.0.1` com token por sessão.
- **Modelos:** baixados na primeira execução para `%LOCALAPPDATA%\ai-detector-tray\models`, com SHA-256 conferido; nunca no git nem no instalador.
- **CI:** GitHub Actions. Lint e testes em todo PR; build Windows em `windows-latest`. Sem deploy: o app só roda no PC do dono.

## Mapa da arquitetura

```
apps/desktop/src-tauri/   Rust: bandeja, autostart, atalho, menu de contexto, C2PA, ciclo de vida do sidecar, cliente HTTP
apps/desktop/src/         TS/React: janela de resultado e de arrastar arquivo
backend/app/              FastAPI local: /v1/detect/{text,image,video}, Detector, tradução, quadros (PyAV), modelos
backend/tests/            pytest
docs/                     Plano e relatórios de benchmark
eval-data/                Amostras de avaliação do dono (fora do git)
```

## Comandos

Todos **não verificados**: o projeto ainda não tem código. Passam a valer quando F0-T01 e F0-T02 forem concluídas. Ao verificar um comando, remova a marca dele.

Backend (`cd backend`):
- Instalar: `uv sync`
- Rodar (dev, sem o app): `AIDT_PORT=8765 AIDT_TOKEN=dev uv run python -m app`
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
- Nada de conteúdo do usuário sai do PC, é gravado em disco ou aparece em log. A única saída de rede é o download de modelos do catálogo, com hash. Exceção só de desenvolvimento: o harness `app.eval` pode chamar APIs externas de detecção com amostras de `eval-data/*/shareable/`; o serviço do app nunca importa `app.eval.external`.
- O Claude nunca faz merge de PR, force push nem push na `main`.
- A API segue `rules/api-conventions.md`; mudança de contrato atualiza juntos o backend e os tipos do desktop no mesmo PR.
- Licença de todo modelo é conferida na página oficial e registrada em `backend/app/detectors/MODELS.md` antes de entrar no código. Uso é pessoal: licenças não comerciais são aceitas; pesos sem licença, não.
- Commits em Conventional Commits; branches `feat/<ID>-<descricao>`, `fix/<ID>-<descricao>` ou `chore/<ID>-<descricao>`.

## Ambiente

O Claude Code roda no terminal local do **Windows**. O hook `.claude/hooks/validate-bash.sh` roda via `bash` (Git Bash). Ele usa `jq` se houver e, senão, `node`.

Detalhes: `.claude/rules/code-style.md`, `.claude/rules/testing.md`, `.claude/rules/api-conventions.md`.

## Plano de desenvolvimento

O plano está em `docs/PLANO-DESENVOLVIMENTO.md`. Para executar tarefas do plano, use `/executar-plano`: ele mostra as tarefas, faz as perguntas antes de começar, cumpre uma tarefa por vez, abre um PR por tarefa e segue para a próxima. Ao concluir qualquer tarefa do plano, marque-a `- [x]`.
