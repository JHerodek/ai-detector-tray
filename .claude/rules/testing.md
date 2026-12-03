# Testes

Meta: **cobertura de linhas ≥ 80%** em cada núcleo (Rust, TS, Python). O CI falha abaixo disso.

| Parte | Framework | Onde ficam | Cobertura |
|---|---|---|---|
| Rust | `cargo test` | módulo `#[cfg(test)]` no próprio arquivo; integração em `src-tauri/tests/` | `cargo llvm-cov --fail-under-lines 80` |
| TS | Vitest + Testing Library | `*.test.ts(x)` ao lado do arquivo testado | thresholds de 80% em `vitest.config.ts` |
| Python | pytest + pytest-cov + httpx | `backend/tests/` espelhando `backend/app/` | `--cov-fail-under=80` |

## Regras

- Testes não acessam rede real, AWS nem modelos reais. Use doubles: `wiremock` (Rust), mocks de `fetch` (TS), `Detector` falso (Python).
- Testes de modelo real são marcados `@pytest.mark.model` e ficam fora da execução padrão (`-m "not model"`).
- Código que só roda no Windows (registro, SendInput, bandeja) fica atrás de uma interface; a lógica é testada pela interface e a parte Windows recebe `#[cfg(windows)]` e um teste manual descrito no PR.
- Toda função que formata o resultado para o usuário tem teste garantindo que a faixa de incerteza e a palavra "estimativa" aparecem.
- Fixtures binárias (imagens, vídeos, arquivos C2PA) ficam em `tests/fixtures/` com um `README.md` registrando a origem e a licença de cada arquivo.
