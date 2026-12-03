# Estilo de código

As ferramentas abaixo impõem a formatação; não repita aqui o que elas já checam. Em caso de conflito, vale a config da ferramenta.

| Parte | Formatação | Lint | Config |
|---|---|---|---|
| Rust (`apps/desktop/src-tauri/`) | `rustfmt` | `clippy -D warnings` | `rustfmt.toml`, `Cargo.toml` `[lints]` |
| TS (`apps/desktop/src/`) | Prettier | ESLint | `eslint.config.js`, `.prettierrc` |
| Python (`backend/`) | `ruff format` | `ruff check` + `mypy` (strict) | `backend/pyproject.toml` |

## Convenções que as ferramentas não impõem

- Código, identificadores, nomes de arquivos e mensagens de commit em inglês. Documentação em português do Brasil. Textos da UI passam por um módulo de strings (`apps/desktop/src/i18n/`); idioma padrão pt-BR.
- Rust: erros com `Result` e `thiserror`. `unwrap`/`expect` não entram em código de produção fora de `main` na inicialização.
- Rust: lógica pura (formatação de resultado, detecção de tipo de arquivo, parsing de argumentos, leitura de C2PA) fica fora dos handlers do Tauri, em módulos testáveis sem janela.
- TS: componentes funcionais com hooks; sem `any` (exceção com comentário explicando o motivo).
- Python: `Detector` é um `Protocol`; cada modelo é um adaptador separado em `backend/app/detectors/`. Endpoints não importam bibliotecas de ML diretamente.
- Tipos do resultado de detecção (`DetectionResult`) são a fonte de verdade em `backend/app/schemas.py`; os tipos Rust e TS espelham esse arquivo.
