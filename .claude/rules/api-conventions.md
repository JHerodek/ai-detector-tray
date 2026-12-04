---
paths:
  - "backend/**"
  - "apps/desktop/src-tauri/src/api/**"
  - "apps/desktop/src/api/**"
---

# Convenções da API de detecção

- REST, JSON, prefixo de versão `/v1`. Mudança incompatível vai para `/v2`; `/v1` continua funcionando até a remoção ser decidida.
- Endpoints: `POST /v1/detect/text` (JSON `{ "text": "..." }`), `POST /v1/detect/image` (multipart, campo `file`), `POST /v1/detect/video` (multipart: 1 a 32 quadros JPEG no campo `frames` + `duration_s`; o vídeo inteiro nunca é enviado, D-07), `DELETE /v1/me/samples`, `GET /v1/health`. Todo `/v1/detect/*` aceita `donate=true` (opt-in, D-06).
- Autenticação: `Authorization: Bearer <token>`. Em produção, access token do Amazon Cognito (D-04); em dev (`AUTH_MODE=dev`), token estático da variável `API_TOKEN`.
- Resposta de sucesso (`DetectionResult`):
  ```json
  {
    "score": 0.62,
    "interval": { "low": 0.45, "high": 0.78 },
    "method": "model",
    "model_id": "string",
    "media_type": "text",
    "disclaimer": "Estimativa; detectores de IA podem errar."
  }
  ```
  `score` e `interval` ficam em `[0, 1]`, com `low <= score <= high`. `method` vale `c2pa`, `model` ou `stub`.
- Erros: `application/problem+json` (RFC 9457) com `type`, `title`, `status`, `detail`. Nunca devolve stack trace.
- Limites de tamanho por tipo de mídia são validados antes de processar e devolvem 413.
- Retenção (D-06): sem `donate=true`, o conteúdo é processado em memória e descartado. Logs nunca incluem conteúdo, nome ou caminho de arquivo; só tipo, tamanho, latência, status e id do usuário. Com `donate=true`, a amostra vai para o `SampleStore`, ligada ao usuário, e `DELETE /v1/me/samples` apaga tudo.
