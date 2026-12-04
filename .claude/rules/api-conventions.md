---
paths:
  - "backend/**"
  - "apps/desktop/src-tauri/src/api/**"
  - "apps/desktop/src-tauri/src/service.rs"
  - "apps/desktop/src/api/**"
---

# Convenções da API do serviço local

O serviço Python roda **no próprio PC**, iniciado pelo app. Não é uma API pública.

- Escuta só em `127.0.0.1`, porta e token definidos pelo app a cada execução (`AIDT_PORT`, `AIDT_TOKEN`). Nunca `0.0.0.0`.
- REST, JSON, prefixo `/v1`.
- Endpoints:
  - `GET /v1/health` (sem token);
  - `GET /v1/models` (estado dos modelos baixados);
  - `POST /v1/detect/text`: JSON `{ "text": "..." }`;
  - `POST /v1/detect/image`: JSON `{ "path": "C:\\..." }` ou multipart `file` (imagem do clipboard);
  - `POST /v1/detect/video`: JSON `{ "path": "C:\\..." }`. O serviço extrai os quadros com PyAV.
- Autenticação: `Authorization: Bearer <AIDT_TOKEN>` em tudo, menos `/v1/health`.
- Caminhos recebidos são entrada não confiável: absolutos, existentes, sem seguir links para fora, tipo conferido por magic bytes, limites de tamanho (413).
- Resposta de sucesso (`DetectionResult`):
  ```json
  {
    "score": 0.62,
    "interval": { "low": 0.45, "high": 0.78 },
    "method": "model",
    "model_id": "string",
    "media_type": "text",
    "language": "pt",
    "disclaimer": "Estimativa; detectores de IA podem errar."
  }
  ```
  `score` e `interval` ficam em `[0, 1]`, com `low <= score <= high`. `method` vale `c2pa`, `model`, `model+translation` ou `stub`. `language` só aparece para texto.
- Erros: `application/problem+json` (RFC 9457) com `type`, `title`, `status`, `detail`. Nunca devolve stack trace. Idioma não suportado → 422 com `type` `.../unsupported-language`.
- Privacidade: o conteúdo é processado em memória e descartado. Logs nunca incluem texto, bytes, nome ou caminho de arquivo; só tipo, tamanho, latência e status. Nenhuma chamada de rede além do download de modelos do catálogo (F3-T04).
