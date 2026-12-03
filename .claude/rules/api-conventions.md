---
paths:
  - "backend/**"
  - "apps/desktop/src-tauri/src/api/**"
  - "apps/desktop/src/api/**"
---

# Convenções da API de detecção

- REST, JSON, prefixo de versão `/v1`. Mudança incompatível vai para `/v2`; `/v1` continua funcionando até a remoção ser decidida.
- Endpoints: `POST /v1/detect/text` (JSON `{ "text": "..." }`), `POST /v1/detect/image` e `POST /v1/detect/video` (multipart, campo `file`), `GET /v1/health`.
- Autenticação: `Authorization: Bearer <token>`. No MVP local, o token vem da variável `API_TOKEN`; contas reais dependem da decisão D-04.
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
- Log e retenção do conteúdo enviado: [PREENCHER] (decisão D-06 no plano). Até a decisão, não crie persistência nova de conteúdo.
