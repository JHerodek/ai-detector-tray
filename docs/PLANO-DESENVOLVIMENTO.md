# Plano de desenvolvimento: ai-detector-tray

> Executado pelo `/executar-plano`, uma tarefa por PR. Toda tarefa é autocontida: o que fazer, onde mexer e como provar que terminou.
> Tarefas com `BLOQUEADA` dependem de uma decisão em aberto (seção 3) e não podem ser executadas até a decisão ser registrada.

## 1. Objetivo e escopo

**Objetivo:** ferramenta **pessoal**, rodando **100% local** no PC Windows do dono, que inicia com o sistema, fica na bandeja e mostra a porcentagem **estimada**, sempre com faixa de incerteza, de um texto, imagem ou vídeo ter sido gerado por IA.

**Dentro do escopo:**
- App de bandeja em Tauri 2 com início automático junto com o Windows.
- Entradas: arrastar arquivo para a janela, colar texto ou imagem na janela (Ctrl+V), atalho global (Ctrl+Shift+I por padrão, configurável) que copia a seleção atual e analisa, e menu de contexto do Explorer para arquivos.
- Detecção híbrida e local: primeiro a procedência C2PA (Rust); sem C2PA, um serviço Python local com modelos open-weights rodando em **CPU**.
- Texto em português por meio de tradução local para o inglês, **condicionada a passar no experimento F3-T06**.
- Instalador Windows **sem assinatura**, com o serviço Python empacotado como executável (sidecar).
- CI com lint, testes e cobertura ≥ 80% nos PRs.

**Fora do escopo:**
- Nuvem, AWS, contas de usuário, limite de uso, cobrança, distribuição pública e assinatura de código.
- Envio de conteúdo para fora do PC (inclui telemetria).
- GPU (o PC é só CPU; pode voltar como melhoria futura).

## 2. Premissas e restrições

- **Prazo:** 1 a 3 meses. **Equipe:** solo. Dedicação semanal: [PREENCHER].
- **Hardware alvo:** PC Windows 10/11 sem GPU dedicada. Toda escolha de modelo precisa caber em CPU com latência aceitável (meta inicial: texto < 3 s, imagem < 5 s, vídeo < 30 s; ajustável após F3-T05).
- **Stack:** Tauri 2 (Rust + TypeScript/React/Vite); serviço Python (FastAPI + uv) empacotado com PyInstaller; PyTorch **CPU-only** ou ONNX Runtime, o que for mais leve para o modelo escolhido.
- **Licenças:** uso pessoal permite licenças não comerciais (NC). Mesmo assim, toda licença é conferida e registrada em `backend/app/detectors/MODELS.md`. Pesos **sem licença declarada** não entram.
- **Limitação técnica:** detectores de IA erram bastante, sobretudo com geradores novos, imagens recomprimidas, texto curto ou traduzido; o produto comunica estimativas. No Windows 11, entradas clássicas de menu de contexto aparecem em "Mostrar mais opções".
- **Rede:** a única saída de rede do app é o download dos modelos na primeira execução, de URLs fixas e com hash verificado.
- **APIs externas só na avaliação:** o harness de avaliação (ferramenta de desenvolvimento, `python -m app.eval`) pode consultar APIs gratuitas de detecção como linha de base, usando apenas amostras de `eval-data/*/shareable/`. O serviço que roda no app nunca chama essas APIs.

## 3. Arquitetura e decisões técnicas

```mermaid
flowchart LR
  subgraph PC["PC do dono (Windows, só CPU)"]
    CM["Menu de contexto<br/>--analyze &quot;%1&quot;"] --> SI[Instância única]
    HK["Atalho global<br/>Ctrl+Shift+I"] --> CB["Copia a seleção<br/>e lê o clipboard"]
    DD["Arrastar / colar"] --> UI["Janela React"]
    SI --> CORE["Núcleo Rust (Tauri)"]
    CB --> CORE
    UI <--> CORE
    CORE --> C2PA{"Tem C2PA?"}
    C2PA -- sim --> RES[DetectionResult]
    C2PA -- não --> HTTP["Cliente HTTP<br/>127.0.0.1 + token por sessão"]
    CORE -- "inicia e encerra" --> SVC
    HTTP --> SVC["Serviço Python (sidecar .exe)<br/>FastAPI /v1/detect/*"]
    SVC --> DET["Detector (Protocol)"]
    DET --> MT["Texto: idioma → tradução pt→en<br/>(se aprovada) → modelo"]
    DET --> MI[Imagem: modelo]
    DET --> MV["Vídeo: PyAV extrai quadros<br/>→ modelo de imagem"]
    DET --> CAL["Calibração<br/>score + intervalo"]
    SVC --> RES
    RES --> TRAY["Bandeja e janela<br/>% + faixa + estimativa"]
    MM["Gerenciador de modelos<br/>%LOCALAPPDATA%"] -. "1ª execução, hash" .-> DET
  end
```

**Decisões tomadas**
- Uso pessoal e local; nada de conteúdo sai do PC.
- Tauri 2 para o app; serviço Python local como sidecar empacotado com PyInstaller, iniciado e encerrado pelo app.
- O serviço só escuta em `127.0.0.1`, numa porta livre escolhida pelo app, e exige um token aleatório gerado a cada execução e passado ao sidecar por variável de ambiente.
- Arquivos são enviados ao serviço **por caminho** (mesma máquina); texto e imagens do clipboard vão no corpo da requisição.
- Vídeo: o serviço extrai quadros com PyAV e os passa pelo detector de imagem.
- Modelos baixados na primeira execução para `%LOCALAPPDATA%\ai-detector-tray\models`, com SHA-256 conferido; não entram no instalador nem no git.
- Contrato `DetectionResult` em `.claude/rules/api-conventions.md`.

**Decisões em aberto** (quem decide: o dono). Ao decidir, troque "Aberta" por "Decidida: <escolha>" e remova `BLOQUEADA` das tarefas dependentes.

| ID | Decisão | Como decidir | Status |
|---|---|---|---|
| D-02 | Modelo por mídia (texto e imagem; vídeo usa o de imagem) | Pelos relatórios de F3-T05 (imagem) e F3-T06 (texto), medidos no PC do dono | Aberta |
| D-08 | Tradução pt→en para texto em português | Pelo experimento F3-T06: aprovada só se a taxa de falso positivo em textos humanos em português traduzidos ficar ≤ [PREENCHER, sugestão: 10%]; senão, português mostra "idioma não suportado" | Aberta |

Candidatos levantados em 04/12/2026 (só páginas do GitHub; model cards do Hugging Face **não verificados**):

| Mídia | Candidato | Licença (fonte) | Observação |
|---|---|---|---|
| Texto | `Hello-SimpleAI/chatgpt-detector-roberta` | **não declarada** no GitHub; conferir o card no HF | leve, CPU; só inglês; treinado em ChatGPT 2022/23 |
| Texto | Fast-DetectGPT (github.com/baoguangsheng/fast-detect-gpt) | código MIT; LLM de pontuação a conferir | gpt-neo-2.7B: provavelmente lento em CPU; medir |
| Imagem | Community Forensics (`OwensLab/commfor-model-384`) | "MIT" só em espelhos; conferir | ViT-Small, bom candidato para CPU |
| Imagem | ClipBased-SyntheticImageDetection (github.com/grip-unina/ClipBased-SyntheticImageDetection) | README diz Apache-2.0; arquivo LICENSE não abriu | leve, baseado em CLIP |
| Imagem | B-Free (github.com/grip-unina/B-Free) | não comercial ("informational and nonprofit purposes") — ok para uso pessoal | mais recente; local dos pesos a confirmar |
| Imagem | UniversalFakeDetect (github.com/WisconsinAIVision/UniversalFakeDetect) | MIT | CLIP ViT-L/14: pesado em CPU; 2023 |

## 4. Fases e marcos

| Fase | Objetivo | Entregáveis | Critério de aceite | Estimativa |
|---|---|---|---|---|
| F0 Fundação | Repositório que compila e testa | serviço e app scaffoldados, CI | CI verde num PR | 1 semana |
| F1 Ponta a ponta | Texto colado/arrastado → serviço local (stub) → % na bandeja | contrato, token local, bandeja, cliente, ciclo de vida do sidecar, janela | `npm run tauri dev` sobe o serviço sozinho e mostra "X% (a–b%) · estimativa" | 2 semanas |
| F2 Entradas | Todas as formas de entrada | autostart, colar, arrastar imagem/vídeo, menu de contexto, atalho | os quatro fluxos chegam ao serviço no Windows | 2 semanas |
| F3 Detecção real | C2PA, medição e modelos reais | C2PA, calibração, benchmark local, adaptadores, gerenciador de modelos | relatórios de benchmark; D-02 e D-08 decididas; score calibrado | 3–4 semanas |
| F4 Empacotamento | Instalar no PC | sidecar PyInstaller, instalador NSIS sem assinatura | instalar, reiniciar e usar sem Python/uv instalados | 1 semana |

## 5. Backlog por fase

Formato: `ID · descrição · prioridade · estimativa · dependências`, seguido de arquivos e critério de aceite.

### F0: Fundação

- [x] **F0-T01** · Scaffold do serviço Python (FastAPI + uv) · P0 · 0,5 d · deps: nenhuma
  - Arquivos: `backend/pyproject.toml`, `backend/app/__init__.py`, `backend/app/main.py`, `backend/tests/test_health.py`, `backend/README.md`.
  - Fazer: projeto uv com `fastapi`, `uvicorn`, `pydantic`, `pydantic-settings`; dev: `pytest`, `pytest-cov`, `httpx`, `ruff`, `mypy`. `GET /v1/health` retorna `{"status": "ok"}`. Configurar ruff, mypy strict e `--cov-fail-under=80` no `pyproject.toml`.
  - Aceite: `cd backend && uv run pytest --cov=app --cov-fail-under=80 && uv run ruff check . && uv run ruff format --check . && uv run mypy app` passa.

- [x] **F0-T02** · Scaffold do app Tauri 2 (React + TS + Vite) · P0 · 1 d · deps: nenhuma
  - Arquivos: `apps/desktop/` inteiro (gerado por `npm create tauri-app@latest`, template React + TypeScript, gerenciador npm), mais `eslint.config.js`, `.prettierrc`, `vitest.config.ts` (thresholds de 80%), `src-tauri/rustfmt.toml`, um teste Vitest e um teste Rust mínimos.
  - Fazer: identificador do app no formato de domínio invertido (ex.: `com.exemplo.aidetectortray`). **Pergunte o valor na Etapa 0**; não invente um domínio. Scripts npm: `lint`, `format`, `test` (vitest com cobertura).
  - Aceite: em `apps/desktop`: `npm ci && npm run lint && npm test && cargo test --manifest-path src-tauri/Cargo.toml && cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` passa.

- [x] **F0-T03** · CI no GitHub Actions · P0 · 0,5 d · deps: F0-T01, F0-T02
  - Arquivos: `.github/workflows/ci.yml`.
  - Fazer: em `pull_request` e push na `main`: job `backend` (ubuntu-latest; uv; lint + testes com cobertura), job `desktop` (windows-latest; Node 22 LTS; Rust stable; `npm ci`, lint, Vitest, `cargo fmt --check`, clippy, `cargo test`). `permissions: contents: read`.
  - Aceite: os dois jobs verdes no PR desta tarefa (`gh pr checks` ou `gh api repos/{owner}/{repo}/commits/<sha>/check-runs`).

- [x] **F0-T04** · Cobertura Rust no CI · P1 · 0,5 d · deps: F0-T03
  - Arquivos: `.github/workflows/ci.yml`.
  - Fazer: instalar `cargo-llvm-cov` no job `desktop` e rodar `cargo llvm-cov --manifest-path apps/desktop/src-tauri/Cargo.toml --fail-under-lines 80`.
  - Aceite: job verde no PR; o log mostra a porcentagem de cobertura.

### F1: Ponta a ponta com texto

- [x] **F1-T01** · Contrato `DetectionResult` e `POST /v1/detect/text` com detector stub · P0 · 1 d · deps: F0-T01
  - Arquivos: `backend/app/schemas.py`, `backend/app/detectors/base.py` (`Detector` Protocol), `backend/app/detectors/stub.py`, `backend/app/routes/detect.py`, `backend/app/errors.py`, `backend/tests/test_detect_text.py`.
  - Fazer: schema conforme `.claude/rules/api-conventions.md`. Stub determinístico (score derivado do hash do texto) com `method: "stub"`, intervalo ±0,15 limitado a [0,1] e `disclaimer` preenchido. Erros em problem+json. Limite de texto: 50.000 caracteres (413 acima disso).
  - Aceite: `uv run pytest` cobre 200 com `low <= score <= high`, 422 problem+json para corpo inválido, 413 para texto grande; cobertura ≥ 80%.

- [x] **F1-T02** · Segurança local: bind em 127.0.0.1 e token por sessão · P0 · 0,5 d · deps: F1-T01
  - Arquivos: `backend/app/auth.py`, `backend/app/config.py`, `backend/app/__main__.py`, `backend/tests/test_auth.py`.
  - Fazer: `python -m app` lê `AIDT_PORT` e `AIDT_TOKEN` do ambiente e sobe o uvicorn **só** em `127.0.0.1`; recusa iniciar sem token. `/v1/detect/*` exige `Authorization: Bearer <AIDT_TOKEN>` (comparação em tempo constante); `/v1/health` é aberto. Sem `.env` com valor real.
  - Aceite: testes de 401 sem token, 401 com token errado, 200 com token certo, e de que a configuração recusa host diferente de `127.0.0.1`.

- [x] **F1-T03** · Ícone de bandeja com menu e tooltip · P0 · 1 d · deps: F0-T02
  - Arquivos: `apps/desktop/src-tauri/src/tray.rs`, `apps/desktop/src-tauri/src/result_format.rs`, `apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src-tauri/tauri.conf.json`.
  - Fazer: bandeja (feature `tray-icon` do Tauri 2) com menu "Abrir", "Sair"; tooltip inicial "Nenhuma análise ainda". Janela principal oculta ao iniciar e fechar só a esconde. `result_format.rs`: função pura `format_tooltip(&DetectionResult) -> String`, que produz `"IA: 62% (45–78%) · estimativa"`.
  - Aceite: `cargo test` com testes de `format_tooltip` (sempre contém faixa e "estimativa"; arredondamento); clippy limpo. Teste manual no Windows descrito no PR.

- [x] **F1-T04** · Cliente HTTP Rust para o serviço local · P0 · 1 d · deps: F1-T02, F0-T02
  - Arquivos: `apps/desktop/src-tauri/src/api/mod.rs`, `apps/desktop/src-tauri/src/api/types.rs`, `apps/desktop/src-tauri/tests/api_client.rs`.
  - Fazer: `reqwest` apontando para `http://127.0.0.1:<porta>` com o token da sessão; tipos espelhando `backend/app/schemas.py`; erros mapeados para um enum (`thiserror`).
  - Aceite: testes com `wiremock` cobrem 200, 401, 413, timeout e problem+json; `cargo test` e clippy passam.

- [x] **F1-T05** · Ciclo de vida do serviço local (sidecar) · P0 · 1,5 d · deps: F1-T04
  - Arquivos: `apps/desktop/src-tauri/src/service.rs`, `apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src-tauri/tests/service.rs`.
  - Fazer: ao iniciar, o app escolhe uma porta livre em `127.0.0.1`, gera um token aleatório (32 bytes, `rand`/`getrandom`), inicia o serviço com `AIDT_PORT` e `AIDT_TOKEN` e espera `GET /v1/health` (timeout 30 s, com mensagem clara na bandeja se falhar). Em dev, o comando é `uv run python -m app` em `backend/` (caminho por variável `AIDT_BACKEND_DIR`); em produção, o executável sidecar de F4-T01. Ao sair, encerra o processo. Se o serviço cair, a bandeja mostra "Serviço parado" e oferece "Reiniciar".
  - Aceite: `cargo test` da escolha de porta, da geração de token e da lógica de espera/reinício com processo falso; teste manual no PR: `npm run tauri dev` sobe o serviço sozinho e o processo some ao sair.

- [x] **F1-T06** · Janela: colar ou arrastar texto e ver o resultado · P0 · 1,5 d · deps: F1-T03, F1-T05
  - Arquivos: `apps/desktop/src/App.tsx`, `apps/desktop/src/components/InputArea.tsx`, `apps/desktop/src/components/ResultCard.tsx`, `apps/desktop/src/lib/formatResult.ts` (+ `.test.ts`), `apps/desktop/src/i18n/pt-BR.ts`, `apps/desktop/src-tauri/src/commands.rs`.
  - Fazer: área que aceita colar texto (Ctrl+V) e soltar um `.txt` (até 1 MB); chama o comando Tauri `analyze_text`, que usa o cliente e atualiza o tooltip. A janela mostra %, faixa, método e o aviso de estimativa; estados: vazio, analisando, resultado, erro.
  - Aceite: Vitest cobre `formatResult` (faixa e "estimativa" sempre presentes) e os estados do `ResultCard`; `cargo test` cobre `analyze_text` com cliente falso. Teste manual no PR.

### F2: Entradas do Windows

- [ ] **F2-T01** · Iniciar com o Windows · P0 · 0,5 d · deps: F1-T03
  - Arquivos: `apps/desktop/src-tauri/src/autostart.rs`, `apps/desktop/src-tauri/src/tray.rs`, `apps/desktop/src-tauri/Cargo.toml`, `apps/desktop/src-tauri/capabilities/*.json`.
  - Fazer: plugin oficial `tauri-plugin-autostart` (confira a versão atual). Item marcável "Iniciar com o Windows" no menu da bandeja, ligado por padrão na primeira execução.
  - Aceite: `cargo test` da lógica de estado do item; clippy limpo. Teste manual: reiniciar o Windows e o app aparece na bandeja.

- [ ] **F2-T02** · Detecção do tipo de mídia e limites de tamanho · P0 · 1 d · deps: F0-T02
  - Arquivos: `apps/desktop/src-tauri/src/media.rs`.
  - Fazer: função pura que classifica bytes/caminho em `Text | Image | Video | Unsupported` por magic bytes (crate `infer` ou equivalente) e extensão; limites: texto 1 MB, imagem 50 MB, vídeo 2 GB.
  - Aceite: `cargo test` com fixtures pequenas (txt, png, jpg, webp, mp4, exe → Unsupported); cobertura do módulo ≥ 80%.

- [ ] **F2-T03** · Endpoints de imagem e vídeo por caminho (stub) · P0 · 1 d · deps: F1-T02
  - Arquivos: `backend/app/routes/detect.py`, `backend/app/files.py`, `backend/app/detectors/stub.py`, `backend/tests/test_detect_media.py`.
  - Fazer: `POST /v1/detect/image` e `/v1/detect/video` com JSON `{ "path": "C:\\..." }`. `files.py` valida: caminho absoluto, arquivo existe, não é link para fora, tipo por magic bytes, limites de F2-T02 (413). `/v1/detect/image` também aceita multipart `file` (imagem do clipboard). Resposta stub com `media_type` correto.
  - Aceite: pytest cobre 200 (por caminho e multipart), 404 (arquivo inexistente), 413, 415 (tipo errado), 422 (caminho relativo) e 401.

- [ ] **F2-T04** · Arrastar e colar imagem e vídeo · P0 · 1 d · deps: F2-T02, F2-T03, F1-T06
  - Arquivos: `apps/desktop/src-tauri/src/api/mod.rs`, `apps/desktop/src-tauri/src/commands.rs`, `apps/desktop/src/components/InputArea.tsx`.
  - Fazer: comando `analyze_file(path)` usa `media.rs` para escolher o endpoint e envia o caminho; colar imagem (Ctrl+V) envia multipart. `Unsupported` mostra erro claro.
  - Aceite: testes `wiremock` para caminho e multipart; Vitest para colar imagem e para a mensagem de tipo não suportado.

- [ ] **F2-T05** · Instância única e argumento `--analyze <caminho>` · P0 · 1 d · deps: F2-T04
  - Arquivos: `apps/desktop/src-tauri/src/cli.rs`, `apps/desktop/src-tauri/src/lib.rs`.
  - Fazer: plugin oficial `tauri-plugin-single-instance`; parsing de `--analyze <caminho>` em função pura; a segunda instância repassa o caminho à primeira, que analisa e mostra a janela de resultado.
  - Aceite: `cargo test` do parser (caminho com espaços, aspas, unicode, argumento ausente).

- [ ] **F2-T06** · Menu de contexto do Explorer · P0 · 1 d · deps: F2-T05
  - Arquivos: hooks NSIS do bundler do Tauri 2 (ex.: `apps/desktop/src-tauri/windows/installer-hooks.nsh`; confira o mecanismo vigente), `apps/desktop/src-tauri/tauri.conf.json`.
  - Fazer: o instalador cria em `HKCU\Software\Classes\*\shell\AnalyzeWithAIDT` o verbo "Analisar com IA Detector", com `command` = `"<exe>" --analyze "%1"`; o desinstalador remove. Só `HKCU`.
  - Aceite: `npm run tauri build` gera o instalador; teste manual: clique direito num arquivo (em "Mostrar mais opções" no Windows 11) analisa o arquivo; a desinstalação remove a entrada.

- [ ] **F2-T07** · Atalho global que analisa a seleção atual · P0 · 1,5 d · deps: F2-T04
  - Arquivos: `apps/desktop/src-tauri/src/hotkey.rs`, `apps/desktop/src-tauri/src/clipboard.rs`, `apps/desktop/src-tauri/Cargo.toml`.
  - Fazer: plugins oficiais `tauri-plugin-global-shortcut` e `tauri-plugin-clipboard-manager`. Atalho padrão Ctrl+Shift+I, configurável. Ao disparar: salva o clipboard atual, simula Ctrl+C (SendInput via crate `windows`, atrás de `#[cfg(windows)]`), espera até 300 ms pela mudança, lê texto ou imagem, analisa e restaura o clipboard anterior. Sem mudança: notifica "Nada selecionado".
  - Aceite: `cargo test` da lógica de decisão (clipboard mudou / não mudou / imagem / texto) com interface falsa; teste manual em navegador e Bloco de Notas.

### F3: Detecção real

- [ ] **F3-T01** · Leitura de C2PA no app · P0 · 1,5 d · deps: F2-T02
  - Arquivos: `apps/desktop/src-tauri/src/provenance.rs`, `apps/desktop/src-tauri/tests/fixtures/` (+ `README.md` com origem e licença de cada arquivo).
  - Fazer: crate `c2pa` (confira versão e features atuais). Manifesto válido indicando geração por IA (termo `digitalSourceType` do IPTC para mídia gerada por algoritmo treinado; confira o termo exato na especificação) → `DetectionResult` com `method: "c2pa"`, score 1,0 e intervalo estreito. Manifesto de captura sem IA vira um sinal no resultado, não "0%". Sem manifesto: `None`.
  - Aceite: `cargo test` com fixtures com e sem manifesto. Sem fixture de licença clara, pare e avise.

- [ ] **F3-T02** · Pipeline híbrido (C2PA → serviço local) · P0 · 0,5 d · deps: F3-T01, F2-T04
  - Arquivos: `apps/desktop/src-tauri/src/commands.rs`, `apps/desktop/src-tauri/src/pipeline.rs`.
  - Fazer: para imagem e vídeo, tenta `provenance` primeiro; só chama o serviço quando retorna `None`.
  - Aceite: testes com C2PA falso e cliente falso provam que o serviço não é chamado quando há C2PA.

- [ ] **F3-T03** · Calibração e harness de avaliação · P0 · 2 d · deps: F1-T01
  - Arquivos: `backend/app/calibration.py`, `backend/app/eval/__main__.py`, `backend/tests/test_calibration.py`, `backend/tests/test_eval.py`.
  - Fazer: calibração (regressão isotônica ou Platt) com intervalo por bootstrap ou conformal, documentado no docstring. Harness `uv run python -m app.eval --media <tipo> --data <dir> --detector <nome>` que lê `<dir>/human/` e `<dir>/ai/` e imprime AUROC, taxa de falso positivo a 90% de detecção, erro de calibração e **latência média por item em CPU**. Testes com dados sintéticos.
  - Aceite: `uv run pytest` passa; o harness roda com o detector stub e dados sintéticos.

- [ ] **F3-T04** · Gerenciador de modelos (download na 1ª execução) · P0 · 1,5 d · deps: F1-T02
  - Arquivos: `backend/app/models_store.py`, `backend/app/detectors/MODELS.md`, `backend/tests/test_models_store.py`.
  - Fazer: catálogo em código (id, URL fixa, SHA-256, licença, tamanho). Baixa para `%LOCALAPPDATA%\ai-detector-tray\models` (configurável), confere o hash, recusa arquivo divergente e não baixa de URL fora do catálogo. Endpoint `GET /v1/models` mostra o estado (ausente, baixando, pronto) para a UI.
  - Aceite: testes com servidor HTTP falso: download ok, hash errado rejeitado, URL fora do catálogo recusada, retomada após falha.

- [ ] **F3-T05** · Benchmark local de detectores de imagem · P0 · 2 d · deps: F3-T03, F3-T04
  - Arquivos: `backend/app/detectors/candidates/` (um adaptador experimental por candidato da seção 3), `backend/app/detectors/MODELS.md`, `docs/benchmarks/imagem.md`, `eval-data/README.md`.
  - Fazer: para cada candidato de imagem, **conferir a licença na página oficial** (pesos sem licença ficam de fora) e registrar em `MODELS.md`. `eval-data/` fica fora do git (adicione ao `.gitignore`); o `README.md` explica como o dono monta `eval-data/imagem/{human,ai}/` com fotos suas e imagens geradas por ferramentas atuais. Rodar o harness em cada candidato **no PC do dono, em CPU** e escrever `docs/benchmarks/imagem.md` com métricas, latência, memória e licença.
  - Aceite: o relatório existe com números reais de cada candidato testado. Sem `eval-data` montado pelo dono, pare e peça.

- [ ] **F3-T06** · Benchmark local de texto e experimento de tradução pt→en · P0 · 2,5 d · deps: F3-T03, F3-T04
  - Arquivos: `backend/app/detectors/candidates/`, `backend/app/translate.py`, `backend/app/langdetect.py`, `docs/benchmarks/texto.md`, `eval-data/README.md`.
  - Fazer: detecção de idioma local; tradutor local pt→en de licença verificada (candidatos a conferir: Argos Translate, modelos OPUS-MT). Medir os candidatos de texto em três conjuntos montados pelo dono: inglês, português original e português traduzido para o inglês. Em `docs/benchmarks/texto.md`, relatar a taxa de falso positivo em textos **humanos** em português traduzidos, comparada à de textos humanos em inglês, além de AUROC e latência.
  - Aceite: relatório com números reais e uma recomendação para D-08 (aprovar ou não a tradução) com base no limite da seção 3.

- [ ] **F3-T10** · Linha de base externa via APIs gratuitas (só avaliação) · P2 · 1,5 d · deps: F3-T03
  - Arquivos: `backend/app/eval/external/` (um adaptador por provedor), `backend/app/eval/external/PROVIDERS.md`, `backend/tests/test_eval_external.py`, `eval-data/README.md`.
  - Fazer: para cada provedor proposto pelo dono na Etapa 0 (candidatos a conferir: Hive, Sightengine, GPTZero ou outros), registrar em `PROVIDERS.md`, com links: se há plano gratuito e seus limites, se os termos permitem uso para avaliação e se o serviço retém o que recebe. Provedor que proíbe avaliação ou retém conteúdo sem opção de desligar fica de fora. Chave só por variável de ambiente (`AIDT_EVAL_<PROVEDOR>_KEY`), nunca em arquivo. O harness ganha `--detector external:<provedor>` e só lê de `eval-data/<mídia>/shareable/{human,ai}/`; respeita o limite do plano gratuito (contador local e pausa entre chamadas). Os relatórios de F3-T05 e F3-T06 incluem a linha externa quando estiver disponível.
  - Aceite: testes com servidor falso (`respx` ou `httpx.MockTransport`): mapeamento da resposta para `DetectionResult`, respeito ao limite e recusa de ler fora de `shareable/`; um teste garante que nada em `backend/app/` fora de `eval/` importa `app.eval.external`. Sem provedor aprovado pelo dono, pare e avise.

- [ ] **F3-T07** · Adaptador de imagem escolhido · P0 · 1,5 d · deps: F3-T05 · BLOQUEADA: decisão D-02
  - Arquivos: `backend/app/detectors/image_<modelo>.py`, `backend/tests/test_image_detector.py`.
  - Fazer: seguir a skill `/add-detector image <modelo>`; carrega pelo gerenciador de modelos; PyTorch CPU ou ONNX Runtime, o que o benchmark indicou.
  - Aceite: testes unitários com fake passam; métricas do harness no PR.

- [ ] **F3-T08** · Vídeo: quadros com PyAV pelo detector de imagem · P0 · 1,5 d · deps: F3-T07, F2-T03
  - Arquivos: `backend/app/detectors/video_frames.py`, `backend/tests/test_video_detector.py`.
  - Fazer: PyAV extrai 8 quadros igualmente espaçados (configurável; menos em vídeos curtos), aplica o detector de imagem e agrega com método documentado; o intervalo fica mais largo com poucos quadros ou quadros discordantes.
  - Aceite: testes com vídeo sintético gerado no teste (PyAV) e detector falso: concordantes, discordantes, 1 quadro; latência medida no PR.

- [ ] **F3-T09** · Adaptador de texto e roteamento por idioma · P0 · 1,5 d · deps: F3-T06 · BLOQUEADA: decisões D-02, D-08
  - Arquivos: `backend/app/detectors/text_<modelo>.py`, `backend/app/routes/detect.py`, `backend/tests/test_text_detector.py`.
  - Fazer: seguir `/add-detector text <modelo>`. Inglês vai direto ao modelo. Português: se D-08 aprovada, traduz e alarga o intervalo pelo fator medido em F3-T06, com `method: "model+translation"`; se reprovada, devolve 422 problem+json "idioma não suportado". Outros idiomas: 422.
  - Aceite: testes com detector e tradutor falsos para en, pt (aprovada e reprovada) e outro idioma.

### F4: Empacotamento e instalação

- [ ] **F4-T01** · Serviço Python como executável (PyInstaller) · P0 · 2 d · deps: F3-T04
  - Arquivos: `backend/aidt-service.spec`, `scripts/build-service.ps1`, `backend/README.md`.
  - Fazer: PyInstaller em modo pasta (onedir), com PyTorch **CPU-only** (ou só ONNX Runtime, se os modelos escolhidos permitirem), sem modelos embutidos. Saída nomeada conforme o padrão de sidecar do Tauri (`aidt-service-<target-triple>.exe`; confira na documentação de `externalBin`).
  - Aceite: `scripts/build-service.ps1` gera o executável; rodá-lo com `AIDT_PORT`/`AIDT_TOKEN` responde em `/v1/health`. Tamanho registrado no PR.

- [ ] **F4-T02** · Instalador Windows sem assinatura com o sidecar · P0 · 1 d · deps: F4-T01, F1-T05, F2-T06
  - Arquivos: `apps/desktop/src-tauri/tauri.conf.json` (`bundle.externalBin`), `scripts/build-installer.ps1`, `docs/INSTALACAO.md`.
  - Fazer: `service.rs` usa o sidecar em produção; o script gera o instalador NSIS sem assinatura. `INSTALACAO.md` explica o aviso do SmartScreen na primeira execução e como liberar.
  - Aceite: teste manual no PR num usuário do Windows sem Python/uv: instalar, reiniciar, o app aparece na bandeja, baixa os modelos e analisa texto, imagem e vídeo.

- [ ] **F4-T03** · Build do instalador no CI em tag · P2 · 0,5 d · deps: F4-T02
  - Arquivos: `.github/workflows/build-installer.yml`.
  - Fazer: em tag `v*`, roda os dois scripts em `windows-latest` e publica o instalador como artefato do workflow (não cria release).
  - Aceite: YAML válido; artefato gerado numa tag de teste disparada pelo dono.

## 6. Estratégia de testes

| Fase | O que testar | Tipos |
|---|---|---|
| F0 | scaffolds compilam; CI roda | smoke |
| F1 | contrato, token local, bind 127.0.0.1, formatação, cliente, ciclo do sidecar | unitário, integração com servidor e processo falsos |
| F2 | tipo de mídia, validação de caminho, parser de argumentos, lógica do atalho | unitário + teste manual no Windows descrito no PR |
| F3 | C2PA, calibração, gerenciador de modelos, adaptadores, idioma/tradução | unitário com fakes; testes `@pytest.mark.model` fora da execução padrão; benchmarks no PC do dono |
| F4 | sidecar empacotado, instalador | smoke manual em Windows limpo |

Meta de cobertura: **≥ 80% de linhas** em Rust, TS e Python, imposta no CI (`.claude/rules/testing.md`).

## 7. Riscos e mitigação

| Risco | Impacto | Probabilidade | Plano de ação |
|---|---|---|---|
| Precisão dos detectores (falsos positivos/negativos; geradores novos derrubam a acurácia) | Alto | Alta | Faixa e "estimativa" sempre; benchmark com amostras atuais do dono; C2PA como sinal determinístico; reavaliar periodicamente |
| Tradução pt→en cria falsos positivos em texto humano | Alto | Média–Alta | Experimento F3-T06 com critério; se reprovar, "idioma não suportado" |
| Modelos lentos ou pesados demais em CPU | Alto | Média | Latência medida no benchmark; preferir ViT pequenos e ONNX; menos quadros por vídeo |
| Executável PyInstaller grande ou bloqueado por antivírus | Médio | Média | PyTorch CPU-only ou ONNX; modo pasta; documentar exceção no antivírus |
| Licenças de pesos ausentes ou não comerciais | Médio | Média | Registrar em `MODELS.md`; sem licença não entra; NC só enquanto for pessoal |
| APIs externas de avaliação mudam plano gratuito, termos ou retêm amostras | Baixo | Média | Só amostras `shareable/`; termos conferidos e registrados em `PROVIDERS.md`; a linha externa é opcional no relatório |
| Menu de contexto escondido no Windows 11 | Baixo | Alta | Documentar; atalho, colar e arrastar como alternativas |
| Simular Ctrl+C falha em alguns apps | Médio | Média | Mensagem "Nada selecionado"; colar na janela como alternativa |

## 8. Definição de pronto

Uma tarefa está pronta quando:
- o critério de aceite da tarefa passou;
- lint e testes das partes afetadas passam, com cobertura ≥ 80%;
- toda saída nova para o usuário mostra faixa de incerteza e "estimativa";
- o contrato `DetectionResult` está igual no serviço, no Rust e no TS;
- nenhum conteúdo do usuário sai do PC nem é gravado em log;
- a tarefa está marcada `- [x]` no mesmo commit;
- o PR está aberto com o ID no título, como verificar e o resultado dos testes (e o teste manual no Windows, quando houver).

## 9. Cronograma

Assume dedicação integral (não confirmada; ver seção 2).

| Semana | Fase |
|---|---|
| 1 | F0 Fundação |
| 2–3 | F1 Ponta a ponta |
| 4–5 | F2 Entradas |
| 6–9 | F3 Detecção real (inclui montar `eval-data` e decidir D-02 e D-08) |
| 10 | F4 Empacotamento |

## 10. Próximos passos

1. F0-T01: scaffold do serviço Python.
2. F0-T02: scaffold do app Tauri.
3. F0-T03: CI.
4. F1-T01: contrato e endpoint de texto com stub.
5. Em paralelo, o dono começa a juntar amostras para `eval-data` (fotos e textos seus, e conteúdo gerado por IA atual), necessárias em F3-T05 e F3-T06.

## Sugestões fora do escopo

Ideias que não entram no backlog sem aprovação:
- Usar GPU quando disponível.
- Usar uma API externa como "segunda opinião" opcional no próprio app (exigiria mandar conteúdo para fora do PC, contra a regra atual).
- Atualização automática do app.
- Histórico local das últimas análises.
- Fine-tune de um detector de texto em português com dados próprios.
- Extensão de navegador com clique direito em texto e imagem.
