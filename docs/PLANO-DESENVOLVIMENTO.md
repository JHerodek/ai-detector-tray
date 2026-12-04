# Plano de desenvolvimento: ai-detector-tray

> Executado pelo `/executar-plano`, uma tarefa por PR. Toda tarefa é autocontida: o que fazer, onde mexer e como provar que terminou.
> Tarefas com `BLOQUEADA` dependem de uma decisão em aberto (seção 3) e não podem ser executadas até a decisão ser registrada.

## 1. Objetivo e escopo

**Objetivo:** lançar o MVP de um app para Windows 10/11 que inicia com o sistema, fica na bandeja e mostra a porcentagem **estimada**, sempre com faixa de incerteza, de um texto, imagem ou vídeo ter sido gerado por IA. O app é público e distribuído.

**Dentro do escopo:**
- App de bandeja em Tauri 2 com início automático junto com o Windows.
- Três formas de entrada: menu de contexto do Explorer (arquivos), arrastar arquivo para a janela do app e atalho global (Ctrl+Shift+I por padrão, configurável) que copia a seleção atual (texto ou imagem) e a analisa.
- Detecção híbrida: leitura local de procedência C2PA; sem C2PA, o backend próprio analisa.
- Backend próprio em FastAPI, com modelos open-weights pré-treinados para texto, imagem e vídeo, hospedado na AWS.
- Contas de usuário e limite de uso (app público).
- CI com lint, testes, cobertura ≥ 80% e build Windows; deploy na AWS pelo CI após merge.
- Instalador Windows.

**Fora do escopo:**
- Cobrança e assinaturas pagas.

## 2. Premissas e restrições

- **Prazo:** 1 a 3 meses para o MVP. **Equipe:** solo.
- **Stack:** Tauri 2 (Rust + TypeScript/React/Vite), Python + FastAPI + uv, Docker, GitHub Actions, AWS.
- **Desenvolvimento:** o Claude Code roda no terminal local do Windows. Build Windows também no CI (`windows-latest`).
- **Dependências externas:** modelos open-weights (licença a conferir), AWS (custo de GPU), certificado de assinatura de código, provedor de autenticação.
- **Limitação técnica:** nenhum detector de IA é preciso o bastante para um veredito; o produto comunica estimativas. No Windows 11, entradas clássicas de menu de contexto aparecem em "Mostrar mais opções".
- **Estimativas** abaixo assumem uma pessoa em tempo integral. Sem confirmação de dedicação: [PREENCHER] dedicação semanal.

## 3. Arquitetura e decisões técnicas

```mermaid
flowchart LR
  subgraph Windows["PC do usuário (Windows)"]
    CM["Menu de contexto do Explorer<br/>--analyze &quot;%1&quot;"] --> SI[Single instance]
    HK["Atalho global<br/>Ctrl+Shift+I"] --> CB["Copia a seleção<br/>e lê o clipboard"]
    DD[Arrastar arquivo] --> UI
    SI --> CORE
    CB --> CORE
    UI["Janela React"] <--> CORE["Núcleo Rust (Tauri)"]
    CORE --> C2PA{"Tem C2PA?"}
    CORE -. "vídeo" .-> FF["FFmpeg sidecar<br/>extrai quadros"] --> HTTP
    C2PA -- sim --> RES[DetectionResult]
    C2PA -- não --> HTTP[Cliente HTTP]
    CORE --> TRAY["Ícone da bandeja<br/>tooltip: % + faixa + estimativa"]
    RES --> TRAY
  end
  HTTP -- "HTTPS + Bearer" --> API
  subgraph AWS
    API["FastAPI /v1/detect/*"] --> DET["Detector (Protocol)"]
    DET --> MT[Modelo de texto]
    DET --> MI[Modelo de imagem]
    DET --> MV["Vídeo: quadros enviados pelo app<br/>passam pelo modelo de imagem"]
    DET --> CAL["Calibração<br/>score + intervalo"]
  end
  API --> RES
```

**Decisões tomadas**
- Tauri 2: o núcleo em Rust é testável sem a janela, e a bandeja e o autostart vêm de plugins oficiais.
- Backend em Python + FastAPI, porque o ecossistema de modelos open-weights é Python.
- Detector como `Protocol` com adaptadores; o modelo stub permite ponta a ponta antes de escolher modelos.
- Contrato `DetectionResult` com `score`, `interval`, `method`, `model_id`, `media_type`, `disclaimer` (ver `.claude/rules/api-conventions.md`).
- API REST `/v1`, erros RFC 9457, Bearer token.
- Deploy só pelo CI após merge; o Claude nunca faz deploy.

**Decisões em aberto** (quem decide: o dono do projeto). Ao decidir, troque "Aberta" por "Decidida: <escolha>" e remova `BLOQUEADA` das tarefas dependentes.

| ID | Decisão | Opções | Status |
|---|---|---|---|
| D-01 | Ferramenta de IaC | Terraform, AWS CDK | Decidida: AWS CDK em Python, em `infra/` |
| D-02 | Modelos open-weights por mídia (texto, imagem, vídeo) e suas licenças | a pesquisar; exigir licença que permita uso comercial | Aberta (pesquisa de candidatos em andamento) |
| D-03 | Hospedagem da inferência na AWS | SageMaker endpoint, ECS em EC2 com GPU, outra | Decidida: texto e imagem em ECS Fargate (CPU); vídeo em SageMaker Asynchronous Inference (GPU, escala a zero). Revisar depois de medir os modelos da D-02 |
| D-04 | Provedor de contas/autenticação | Amazon Cognito, outro provedor OIDC | Decidida: Amazon Cognito (user pool + OAuth 2.0 com PKCE no desktop) |
| D-05 | Certificado de assinatura de código | OV, EV, serviço de assinatura em nuvem | Decidida: serviço de assinatura da Microsoft (Trusted Signing), se o dono for elegível; senão, certificado OV com chave em HSM na nuvem. Elegibilidade a confirmar pelo dono |
| D-06 | Política de log e retenção do conteúdo enviado (LGPD) | não reter; reter por N dias; outra | Decidida: por padrão o conteúdo é processado em memória e descartado, e logs têm só metadados. Retenção apenas com opt-in explícito do usuário ("doar amostras"), revogável, com exclusão sob pedido |
| D-07 | Upload de vídeo: arquivo inteiro ou quadros amostrados no desktop | arquivo inteiro; quadros no cliente | Decidida: o desktop extrai quadros (FFmpeg em build LGPL, como sidecar) e envia só os quadros |

## 4. Fases e marcos

| Fase | Objetivo | Entregáveis | Critério de aceite | Estimativa |
|---|---|---|---|---|
| F0 Fundação | Repositório que compila e testa | backend e desktop scaffoldados, CI | CI verde num PR | 1 semana |
| F1 Ponta a ponta | Texto arrastado → backend stub → % na bandeja | endpoint de texto, bandeja, cliente HTTP, janela | arrastar `.txt` mostra "X% (a–b%), estimativa" no tooltip | 2 semanas |
| F2 Entradas Windows | Todas as formas de entrada | autostart, atalho, menu de contexto, imagem e vídeo (stub) | os três fluxos chegam ao backend no Windows | 2 semanas |
| F3 Detecção real | C2PA e modelos reais | C2PA local, adaptadores, calibração, avaliação | métricas reportadas pelo harness; score calibrado | 3 semanas |
| F4 Público | Contas e limites | autenticação, login no app, rate limit, privacidade | usuário cria conta, faz login e é limitado | 2 semanas |
| F5 AWS e distribuição | Produção | IaC, deploy no CI, instalador assinado | merge na `main` faz deploy; instalador assinado gerado | 2 semanas |

## 5. Backlog por fase

Formato: `ID · descrição · prioridade · estimativa · dependências`, seguido de arquivos e critério de aceite.

### F0: Fundação

- [ ] **F0-T01** · Scaffold do backend FastAPI com uv · P0 · 0,5 d · deps: nenhuma
  - Arquivos: `backend/pyproject.toml`, `backend/app/__init__.py`, `backend/app/main.py`, `backend/tests/test_health.py`, `backend/README.md`.
  - Fazer: projeto uv com `fastapi`, `uvicorn`, `pydantic`; dev: `pytest`, `pytest-cov`, `httpx`, `ruff`, `mypy`. `GET /v1/health` retorna `{"status": "ok"}`. Configurar ruff, mypy strict e `--cov-fail-under=80` no `pyproject.toml`.
  - Aceite: `cd backend && uv run pytest --cov=app --cov-fail-under=80 && uv run ruff check . && uv run ruff format --check . && uv run mypy app` passa.

- [ ] **F0-T02** · Scaffold do app Tauri 2 (React + TS + Vite) · P0 · 1 d · deps: nenhuma
  - Arquivos: `apps/desktop/` inteiro (gerado por `npm create tauri-app@latest`, template React + TypeScript, gerenciador npm), mais `eslint.config.js`, `.prettierrc`, `vitest.config.ts` (thresholds de 80%), `src-tauri/rustfmt.toml`, um teste Vitest e um teste Rust mínimos.
  - Fazer: identificador do app no formato de domínio invertido (ex.: `com.exemplo.aidetectortray`). **Pergunte o valor na Etapa 0**; não invente um domínio. Scripts npm: `lint`, `format`, `test` (vitest com cobertura).
  - Aceite: em `apps/desktop`: `npm ci && npm run lint && npm test && cargo test --manifest-path src-tauri/Cargo.toml && cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` passa.

- [ ] **F0-T03** · CI no GitHub Actions · P0 · 0,5 d · deps: F0-T01, F0-T02
  - Arquivos: `.github/workflows/ci.yml`.
  - Fazer: em `pull_request` e push na `main`: job `backend` (ubuntu-latest; uv; lint + testes com cobertura), job `desktop` (windows-latest; Node 22 LTS; Rust stable; `npm ci`, lint, Vitest, `cargo fmt --check`, clippy, `cargo test`). `permissions: contents: read`.
  - Aceite: `gh pr checks` do PR desta tarefa mostra os dois jobs verdes.

- [ ] **F0-T04** · Cobertura Rust no CI · P1 · 0,5 d · deps: F0-T03
  - Arquivos: `.github/workflows/ci.yml`.
  - Fazer: instalar `cargo-llvm-cov` no job `desktop` e rodar `cargo llvm-cov --manifest-path apps/desktop/src-tauri/Cargo.toml --fail-under-lines 80`.
  - Aceite: job verde no PR; o log mostra a porcentagem de cobertura.

### F1: Ponta a ponta com texto

- [ ] **F1-T01** · Contrato `DetectionResult` e `POST /v1/detect/text` com detector stub · P0 · 1 d · deps: F0-T01
  - Arquivos: `backend/app/schemas.py`, `backend/app/detectors/base.py` (`Detector` Protocol), `backend/app/detectors/stub.py`, `backend/app/routes/detect.py`, `backend/app/errors.py`, `backend/tests/test_detect_text.py`.
  - Fazer: schema conforme `.claude/rules/api-conventions.md`. Stub determinístico (ex.: score derivado do hash do texto) com `method: "stub"`, intervalo ±0,15 limitado a [0,1] e `disclaimer` preenchido. Erros em problem+json. Limite de texto: 50.000 caracteres (413 acima disso).
  - Aceite: `uv run pytest` cobre 200 com `low <= score <= high`, 422 problem+json para corpo inválido, 413 para texto grande; cobertura ≥ 80%.

- [ ] **F1-T02** · Autenticação Bearer com token estático (dev) · P0 · 0,5 d · deps: F1-T01
  - Arquivos: `backend/app/auth.py`, `backend/app/config.py`, `backend/tests/test_auth.py`, `backend/.env.example`.
  - Fazer: token lido de `API_TOKEN` (pydantic-settings). `/v1/detect/*` exige `Authorization: Bearer`; `/v1/health` é aberto. `.env.example` sem valor real.
  - Aceite: testes de 401 sem token, 401 com token errado e 200 com token certo passam.

- [ ] **F1-T03** · Ícone de bandeja com menu e tooltip · P0 · 1 d · deps: F0-T02
  - Arquivos: `apps/desktop/src-tauri/src/tray.rs`, `apps/desktop/src-tauri/src/result_format.rs`, `apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src-tauri/tauri.conf.json`.
  - Fazer: bandeja (feature `tray-icon` do Tauri 2) com menu "Abrir", "Sair"; tooltip inicial "Nenhuma análise ainda". Janela principal oculta ao iniciar e fechar só a esconde. `result_format.rs`: função pura `format_tooltip(&DetectionResult) -> String`, que produz `"IA: 62% (45–78%) · estimativa"`.
  - Aceite: `cargo test` com testes de `format_tooltip` (sempre contém faixa e "estimativa"; arredondamento); clippy limpo. Teste manual no Windows descrito no PR: ícone aparece, menu funciona.

- [ ] **F1-T04** · Cliente HTTP Rust para `/v1/detect/text` · P0 · 1 d · deps: F1-T02, F0-T02
  - Arquivos: `apps/desktop/src-tauri/src/api/mod.rs`, `apps/desktop/src-tauri/src/api/types.rs`, `apps/desktop/src-tauri/src/config.rs`, `apps/desktop/src-tauri/tests/api_client.rs`.
  - Fazer: `reqwest` (rustls). URL base e token vindos de variáveis `AIDT_API_URL` e `AIDT_API_TOKEN` (o cofre do Windows entra em F4). Tipos espelhando `backend/app/schemas.py`. Erros mapeados para um enum (`thiserror`).
  - Aceite: testes com `wiremock` cobrem 200, 401, 413, timeout e problem+json; `cargo test` e clippy passam.

- [ ] **F1-T05** · Janela de arrastar arquivo de texto e exibição do resultado · P0 · 1,5 d · deps: F1-T03, F1-T04
  - Arquivos: `apps/desktop/src/App.tsx`, `apps/desktop/src/components/DropZone.tsx`, `apps/desktop/src/components/ResultCard.tsx`, `apps/desktop/src/lib/formatResult.ts` (+ `.test.ts`), `apps/desktop/src-tauri/src/commands.rs`.
  - Fazer: soltar um `.txt` (até 1 MB) chama o comando Tauri `analyze_file`, que lê o arquivo, chama o cliente e atualiza o tooltip. A janela mostra %, faixa, método e o aviso de estimativa; estados: vazio, analisando, resultado, erro.
  - Aceite: Vitest cobre `formatResult` (faixa e "estimativa" sempre presentes) e os estados do `ResultCard`; `cargo test` cobre `analyze_file` com cliente falso. Teste manual no Windows no PR: arrastar `.txt` mostra o resultado com o backend local.

- [ ] **F1-T06** · Docker do backend para dev local · P1 · 0,5 d · deps: F1-T02
  - Arquivos: `backend/Dockerfile`, `backend/.dockerignore`, `compose.yaml`.
  - Fazer: imagem multi-stage com uv, usuário não-root, `uvicorn` na porta 8000; `compose.yaml` lê `API_TOKEN` do ambiente.
  - Aceite: `docker build -t aidt-backend backend` conclui; `docker compose up -d` e `curl -s localhost:8000/v1/health` retorna `{"status":"ok"}`. Se o Docker não estiver disponível, pare e avise.

### F2: Entradas do Windows

- [ ] **F2-T01** · Iniciar com o Windows · P0 · 0,5 d · deps: F1-T03
  - Arquivos: `apps/desktop/src-tauri/src/autostart.rs`, `apps/desktop/src-tauri/src/tray.rs`, `apps/desktop/src-tauri/Cargo.toml`, `apps/desktop/src-tauri/capabilities/*.json`.
  - Fazer: plugin oficial `tauri-plugin-autostart` (confira a versão atual). Item marcável "Iniciar com o Windows" no menu da bandeja, ligado por padrão na primeira execução.
  - Aceite: `cargo test` da lógica de estado do item; clippy limpo. Teste manual no PR: reiniciar o Windows e o app aparece na bandeja.

- [ ] **F2-T02** · Detecção do tipo de mídia e limites de tamanho · P0 · 1 d · deps: F0-T02
  - Arquivos: `apps/desktop/src-tauri/src/media.rs`.
  - Fazer: função pura que classifica bytes/caminho em `Text | Image | Video | Unsupported` por magic bytes (crate `infer` ou equivalente) e extensão; limites: texto 1 MB, imagem 20 MB, vídeo 200 MB.
  - Aceite: `cargo test` com fixtures pequenas (txt, png, jpg, webp, mp4, exe → Unsupported); cobertura do módulo ≥ 80%.

- [ ] **F2-T03** · Endpoints de imagem e vídeo (stub) · P0 · 1 d · deps: F1-T02
  - Arquivos: `backend/app/routes/detect.py`, `backend/app/detectors/stub.py`, `backend/tests/test_detect_media.py`.
  - Fazer: `POST /v1/detect/image` multipart (campo `file`, até 20 MB). `POST /v1/detect/video` multipart com 1 a 32 quadros JPEG no campo `frames` (até 2 MB cada) e o campo `duration_s` (decisão D-07). Validação de tipo por magic bytes; acima dos limites → 413. Resposta stub com `media_type` correto.
  - Aceite: pytest cobre 200, 413, 415 (tipo errado), 422 (0 ou mais de 32 quadros) e 401.

- [ ] **F2-T04** · Arrastar imagem no desktop · P0 · 1 d · deps: F2-T02, F2-T03, F1-T05
  - Arquivos: `apps/desktop/src-tauri/src/api/mod.rs`, `apps/desktop/src-tauri/src/commands.rs`, `apps/desktop/src/components/DropZone.tsx`.
  - Fazer: `analyze_file` usa `media.rs` para rotear texto e imagem para o endpoint certo (upload multipart). Vídeo mostra "Análise de vídeo em breve" até F2-T08. `Unsupported` mostra erro claro.
  - Aceite: testes `wiremock` para upload de imagem; Vitest para as mensagens de vídeo e de tipo não suportado.

- [ ] **F2-T05** · Instância única e argumento `--analyze <caminho>` · P0 · 1 d · deps: F2-T04
  - Arquivos: `apps/desktop/src-tauri/src/cli.rs`, `apps/desktop/src-tauri/src/lib.rs`.
  - Fazer: plugin oficial `tauri-plugin-single-instance`; parsing de `--analyze <caminho>` em função pura; a segunda instância repassa o caminho à primeira, que analisa e mostra a janela de resultado.
  - Aceite: `cargo test` do parser (caminho com espaços, aspas, unicode, argumento ausente).

- [ ] **F2-T06** · Menu de contexto do Explorer · P0 · 1 d · deps: F2-T05
  - Arquivos: `apps/desktop/src-tauri/windows/installer-hooks.nsh` (ou o mecanismo de hooks NSIS do bundler do Tauri 2 vigente), `apps/desktop/src-tauri/tauri.conf.json`.
  - Fazer: o instalador cria em `HKCU\Software\Classes\*\shell\AnalyzeWithAIDT` o verbo "Analisar com IA Detector", com `command` = `"<exe>" --analyze "%1"`; o desinstalador remove. Só `HKCU`.
  - Aceite: `npm run tauri build` gera o instalador; teste manual no PR: clique direito num arquivo (em "Mostrar mais opções" no Windows 11) analisa o arquivo; a desinstalação remove a entrada.

- [ ] **F2-T07** · Atalho global que analisa a seleção atual · P0 · 1,5 d · deps: F2-T04
  - Arquivos: `apps/desktop/src-tauri/src/hotkey.rs`, `apps/desktop/src-tauri/src/clipboard.rs`, `apps/desktop/src-tauri/Cargo.toml`.
  - Fazer: plugins oficiais `tauri-plugin-global-shortcut` e `tauri-plugin-clipboard-manager`. Atalho padrão Ctrl+Shift+I, configurável. Ao disparar: salva o clipboard atual, simula Ctrl+C (SendInput via crate `windows`, atrás de `#[cfg(windows)]`), espera até 300 ms pela mudança, lê texto ou imagem, analisa e restaura o clipboard anterior. Sem mudança: notifica "Nada selecionado".
  - Aceite: `cargo test` da lógica de decisão (clipboard mudou / não mudou / imagem / texto) com interface falsa; teste manual no PR em navegador e Bloco de Notas.

- [ ] **F2-T08** · Extração de quadros de vídeo no desktop e envio · P0 · 2 d · deps: F2-T04
  - Arquivos: `apps/desktop/src-tauri/src/frames.rs`, `apps/desktop/src-tauri/tauri.conf.json` (`bundle.externalBin`), `apps/desktop/src-tauri/binaries/README.md`, `apps/desktop/src-tauri/src/api/mod.rs`, `apps/desktop/src-tauri/tests/frames.rs`.
  - Fazer: FFmpeg como sidecar do Tauri (decisão D-07). O binário **não** é versionado: o `README.md` diz de onde baixar um build LGPL para Windows, como conferir o hash e o nome esperado pelo Tauri; o CI baixa e confere o hash. `frames.rs` calcula os instantes de forma pura (padrão: 16 quadros igualmente espaçados; menos se o vídeo for curto), chama o FFmpeg, redimensiona o lado maior para 1024 px e codifica em JPEG. Envia para `/v1/detect/video` com `duration_s`. Vídeo acima de 200 MB → erro claro antes de extrair.
  - Aceite: `cargo test` da função pura de instantes (vídeo de 1 s, 10 s, 2 h) e do montador do multipart com `wiremock`; teste com FFmpeg real marcado `#[ignore]`. Teste manual no PR: arrastar um `.mp4` mostra o resultado. Se não houver build LGPL com licença e hash verificáveis, pare e avise.

### F3: Detecção real

- [ ] **F3-T01** · Leitura de C2PA no desktop · P0 · 1,5 d · deps: F2-T02
  - Arquivos: `apps/desktop/src-tauri/src/provenance.rs`, `apps/desktop/src-tauri/tests/fixtures/` (+ `README.md` com origem e licença de cada arquivo).
  - Fazer: crate `c2pa` (confira versão e features atuais). Se houver manifesto válido indicando geração por IA (ex.: `digitalSourceType` do IPTC para mídia gerada por algoritmo treinado; confira o termo exato na especificação), devolve `DetectionResult` com `method: "c2pa"`, score 1,0 e intervalo estreito; manifesto que indica captura sem IA vira um sinal registrado no resultado, não um "0%". Sem manifesto: `None`.
  - Aceite: `cargo test` com fixtures com e sem manifesto. Se não houver fixture de licença clara, pare e avise.

- [ ] **F3-T02** · Pipeline híbrido (C2PA → backend) · P0 · 0,5 d · deps: F3-T01, F2-T04
  - Arquivos: `apps/desktop/src-tauri/src/commands.rs`, `apps/desktop/src-tauri/src/pipeline.rs`.
  - Fazer: para imagem e vídeo, tenta `provenance` primeiro; só chama o backend quando retorna `None`.
  - Aceite: testes com C2PA falso e cliente falso provam que o backend não é chamado quando há C2PA.

- [ ] **F3-T03** · Harness de avaliação e módulo de calibração · P0 · 2 d · deps: F1-T01
  - Arquivos: `backend/app/calibration.py`, `backend/app/eval/__main__.py`, `backend/tests/test_calibration.py`, `backend/tests/test_eval.py`.
  - Fazer: calibração (ex.: regressão isotônica ou Platt) com intervalo por bootstrap ou conformal, documentado no docstring; harness `uv run python -m app.eval --media <tipo> --data <dir>` que imprime AUROC, FPR a TPR 0,95 e erro de calibração. Testes com dados sintéticos.
  - Aceite: `uv run pytest` passa; o harness roda com o detector stub e dados sintéticos.

- [ ] **F3-T04** · Adaptador do modelo de texto · P0 · 2 d · deps: F3-T03 · BLOQUEADA: decisão D-02
  - Arquivos: `backend/app/detectors/text_<modelo>.py`, `backend/app/detectors/MODELS.md`, `backend/tests/test_text_detector.py`.
  - Fazer: seguir a skill `/add-detector text <modelo>`.
  - Aceite: testes unitários com fake passam; métricas do harness no PR.

- [ ] **F3-T05** · Adaptador do modelo de imagem · P0 · 2 d · deps: F3-T03 · BLOQUEADA: decisão D-02
  - Arquivos: `backend/app/detectors/image_<modelo>.py`, `backend/app/detectors/MODELS.md`, `backend/tests/test_image_detector.py`.
  - Fazer: seguir a skill `/add-detector image <modelo>`.
  - Aceite: idem F3-T04.

- [ ] **F3-T06** · Detecção de vídeo a partir dos quadros recebidos · P0 · 1,5 d · deps: F3-T05, F2-T03 · BLOQUEADA: decisão D-02
  - Arquivos: `backend/app/detectors/video_frames.py`, `backend/tests/test_video_detector.py`.
  - Fazer: aplicar o detector de imagem a cada quadro recebido (os quadros já vêm extraídos pelo desktop, D-07) e agregar com método documentado; o intervalo fica mais largo quando há poucos quadros ou eles discordam entre si.
  - Aceite: testes com quadros sintéticos e detector de imagem falso (concordantes, discordantes, 1 quadro); métricas no PR.

### F4: App público

- [ ] **F4-T01** · Validação de JWT do Cognito no backend · P0 · 1,5 d · deps: F1-T02
  - Arquivos: `backend/app/auth.py`, `backend/app/config.py`, `backend/tests/test_auth.py`.
  - Fazer: validar access tokens do Amazon Cognito (D-04): assinatura pelo JWKS do user pool (com cache), `iss`, `exp`, `token_use` e `client_id`. Região, user pool id e client id vêm de configuração. O token estático de F1-T02 só vale com `AUTH_MODE=dev`.
  - Aceite: testes com JWKS falso: token válido, expirado, emissor errado, `client_id` errado, `token_use` errado.

- [ ] **F4-T02** · Login no desktop e token no Credential Manager · P0 · 2 d · deps: F4-T01, F1-T04
  - Arquivos: `apps/desktop/src-tauri/src/auth.rs`, `apps/desktop/src/components/Login.tsx`.
  - Fazer: OAuth 2.0 Authorization Code com PKCE na tela de login do Cognito, aberta no navegador do sistema, com redirect para loopback local (`http://127.0.0.1:<porta>`; confira na documentação do Cognito se loopback é aceito como callback e, se não for, pare e avise). Tokens guardados com o crate `keyring`; renovação automática pelo refresh token.
  - Aceite: testes da geração de PKCE e da lógica de renovação com relógio falso; teste manual de login no PR.

- [ ] **F4-T03** · Limite de uso por usuário · P1 · 1 d · deps: F4-T01
  - Arquivos: `backend/app/ratelimit.py`, `backend/tests/test_ratelimit.py`.
  - Fazer: interface `RateLimiter` com implementação em memória (testes e dev) e em DynamoDB (produção, contador por usuário e janela). Limites por configuração.
  - Aceite: teste devolve 429 problem+json com `Retry-After` ao exceder o limite; a implementação DynamoDB é testada com cliente falso.

- [ ] **F4-T04** · Privacidade: consentimento e doação opt-in de amostras · P0 · 2 d · deps: F4-T01
  - Arquivos: `docs/PRIVACIDADE.md`, `backend/app/donations.py`, `backend/app/routes/detect.py`, `backend/tests/test_donations.py`, `apps/desktop/src/components/Consent.tsx`, `apps/desktop/src-tauri/src/settings.rs`.
  - Fazer (decisão D-06): por padrão nada é retido e os logs têm só metadados. Na primeira execução, tela de consentimento com "Doar amostras para melhorar o detector" **desligado** por padrão; a opção fica também no menu da bandeja e pode ser revogada. Com opt-in, o desktop envia `donate=true` e o backend grava a amostra em armazenamento de objetos (interface `SampleStore`; S3 criptografado em produção), ligada ao id do usuário para permitir exclusão. Endpoint `DELETE /v1/me/samples` apaga tudo do usuário. `PRIVACIDADE.md` descreve exatamente isso.
  - Aceite: testes provam que sem `donate=true` nada é gravado, que com opt-in grava e que o `DELETE` apaga; revisão do agente `privacy-reviewer` sem achados bloqueantes.

### F5: AWS e distribuição

- [ ] **F5-T01** · Infraestrutura em AWS CDK (Python) · P0 · 3 d · deps: F1-T06, F4-T03, F4-T04
  - Arquivos: `infra/` (app CDK Python gerenciado com uv: `infra/app.py`, `infra/stacks/`, `infra/tests/`).
  - Fazer (D-01, D-03, D-04, D-06): stacks separadas para rede, Cognito user pool e app client (PKCE), serviço ECS Fargate (CPU) com a imagem do backend atrás de um load balancer HTTPS, SageMaker Asynchronous Inference para vídeo (imagem do modelo e tipo de instância como parâmetros, com escala até zero), tabela DynamoDB do rate limit e bucket S3 criptografado e privado para doações. Nenhum segredo no código. Sem contexto de conta real, use valores de exemplo em `cdk.json`.
  - Aceite: `cd infra && uv run pytest` (testes de asserção de template do CDK: bucket privado e criptografado, sem chaves estáticas, Fargate sem IP público) e `npx cdk synth` passam localmente. Nunca rodar `cdk deploy`.

- [ ] **F5-T02** · Workflow de deploy pelo CI após merge · P0 · 1 d · deps: F5-T01
  - Arquivos: `.github/workflows/deploy.yml`.
  - Fazer: dispara em push na `main`; autentica na AWS por OIDC (`aws-actions/configure-aws-credentials` com role, sem chaves estáticas); `cdk deploy` só dentro do CI, em environment protegido do GitHub com aprovação manual.
  - Aceite: YAML válido; revisão do `security-auditor` sem achados críticos. O primeiro deploy real é disparado pelo dono do projeto.

- [ ] **F5-T03** · Workflow de release do instalador assinado · P0 · 1 d · deps: F2-T06, F2-T08
  - Arquivos: `.github/workflows/release.yml`, `CHANGELOG.md`.
  - Fazer (D-05): em tag `v*`, build em `windows-latest`, baixa e confere o FFmpeg (F2-T08), assina com o serviço de assinatura da Microsoft (ou com o certificado OV, se o dono informar na Etapa 0 que não é elegível), com credenciais só via secrets do GitHub; cria rascunho de release. Sem os secrets configurados, o job falha com mensagem clara: não gera instalador sem assinatura em silêncio.
  - Aceite: YAML válido; `/release-check` passa num dry run. Publicar a release é ação do dono. Pré-requisito manual do dono: conta e perfil de assinatura criados e secrets cadastrados.

## 6. Estratégia de testes

| Fase | O que testar | Tipos |
|---|---|---|
| F0 | scaffolds compilam; CI roda | smoke |
| F1 | contrato da API, auth, formatação do resultado, cliente HTTP | unitário, integração com servidor falso |
| F2 | tipo de mídia, parser de argumentos, lógica do atalho e do clipboard | unitário + teste manual no Windows descrito no PR |
| F3 | C2PA, calibração, adaptadores | unitário com fakes; testes `@pytest.mark.model` fora da execução padrão; métricas do harness |
| F4 | JWT, renovação de token, rate limit | unitário com JWKS e relógio falsos |
| F5 | IaC e workflows | `plan`/`synth`, validação de YAML |

Meta de cobertura: **≥ 80% de linhas** em Rust, TS e Python, imposta no CI (`.claude/rules/testing.md`).

## 7. Riscos e mitigação

| Risco | Impacto | Probabilidade | Plano de ação |
|---|---|---|---|
| Precisão dos detectores (falsos positivos e negativos; modelos envelhecem com novos geradores) | Alto | Alta | Exibir sempre faixa e "estimativa"; harness de avaliação; C2PA como sinal determinístico; reavaliar modelos periodicamente |
| Custo de GPU na AWS, sobretudo vídeo | Alto | Média | Amostrar poucos quadros; limites de tamanho e duração; rate limit; escalar a zero se D-03 permitir; definir orçamento [PREENCHER] |
| Instalador sem assinatura (alerta do SmartScreen) | Médio | Alta até D-05 | Decidir D-05 antes do lançamento público; `/release-check` bloqueia sem certificado |
| Licença dos modelos proíbe uso comercial | Alto | Média | Conferir e registrar licença em `MODELS.md` antes de codar (skill `add-detector`) |
| Menu de contexto escondido no Windows 11 ("Mostrar mais opções") | Baixo | Alta | Documentar na UI; atalho global e arrastar como alternativas |
| Simular Ctrl+C falha em alguns apps | Médio | Média | Mensagem "Nada selecionado"; testar em apps comuns; arrastar como alternativa |

## 8. Definição de pronto

Uma tarefa está pronta quando:
- o critério de aceite da tarefa passou;
- lint e testes das partes afetadas passam, com cobertura ≥ 80%;
- toda saída nova para o usuário mostra faixa de incerteza e "estimativa";
- o contrato `DetectionResult` está igual no backend, no Rust e no TS;
- a tarefa está marcada `- [x]` no mesmo commit;
- o PR está aberto com o ID no título, como verificar e o resultado dos testes (e o teste manual no Windows, quando houver).

## 9. Cronograma

Assume dedicação integral (não confirmada; ver seção 2).

| Semana | Fase |
|---|---|
| 1 | F0 Fundação |
| 2–3 | F1 Ponta a ponta |
| 4–5 | F2 Entradas do Windows |
| 6–8 | F3 Detecção real (depende de D-02 até o início da semana 6) |
| 9–10 | F4 App público (depende de D-04, D-06) |
| 11–12 | F5 AWS e distribuição (depende de D-01, D-03, D-05) |

## 10. Próximos passos

1. F0-T01: scaffold do backend.
2. F0-T02: scaffold do app Tauri.
3. F0-T03: CI.
4. F1-T01: contrato e endpoint de texto com stub.
5. Em paralelo, decidir D-02 (modelos e licenças) antes da semana 6.

## Sugestões fora do escopo

Ideias que não entram no backlog sem aprovação:
- Atualização automática do app (plugin de updater do Tauri).
- Extensão de navegador com clique direito em texto e imagem.
- Histórico local das últimas análises.
- Fine-tune dos modelos com dados próprios (depois do MVP).
- Versões para macOS e Linux.
