---
name: add-detector
description: Pluga um novo modelo de detecção (texto, imagem ou vídeo) no backend atrás da interface Detector, com testes e registro de licença. Use quando o usuário pedir para adicionar, trocar ou testar um modelo detector.
argument-hint: "<media-type> <model-id>"
---

Entrada: `$ARGUMENTS` = tipo de mídia (`text`, `image` ou `video`) e o identificador do modelo.

1. **Licença primeiro.** Encontre a licença do modelo na página oficial dele. O uso é pessoal: licenças não comerciais são aceitas, mas pesos sem licença declarada, não. Se não achar a licença, pare e pergunte ao usuário. Não invente a licença.
2. Registre o modelo em `backend/app/detectors/MODELS.md`: id, mídia, licença com link (marque NC se não comercial), URL e SHA-256 dos pesos, tamanho, latência em CPU, data da verificação.
3. Crie `backend/app/detectors/<media>_<nome>.py` implementando o `Detector` `Protocol`. Carregue o modelo de forma lazy pelo gerenciador de modelos (`backend/app/models_store.py`), em CPU; nada de `trust_remote_code` sem revisão.
4. Converta a saída do modelo em `DetectionResult` usando o módulo de calibração, que produz score e intervalo (`backend/app/calibration.py`). Nunca devolva score sem intervalo.
5. Testes:
   - unitário com o modelo substituído por um fake (forma da saída, limites `[0,1]`, `low <= score <= high`);
   - teste com o modelo real marcado `@pytest.mark.model` (fora da execução padrão).
6. Registre o adaptador na fábrica de detectores, atrás de uma configuração (`DETECTOR_<MEDIA>`). O padrão continua o anterior até o usuário trocar.
7. Rode `uv run python -m app.eval --media <media>` se o harness de avaliação existir e cole as métricas no PR.
8. Peça revisão ao agente `ml-eval-reviewer` antes de abrir o PR.
