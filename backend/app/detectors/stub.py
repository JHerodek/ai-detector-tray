"""Detector stub: não é um modelo; serve para validar o contrato ponta a ponta.

O score é derivado do hash SHA-256 do texto, então é determinístico e não depende de
nenhum modelo. Nunca deve ser apresentado como resultado real (method = "stub").
"""

import hashlib

from app.schemas import DetectionResult, Interval

STUB_MODEL_ID = "stub-sha256-v1"
DISCLAIMER = "Estimativa; detectores de IA podem errar."
HALF_WIDTH = 0.15
_PRECISION = 4


def score_from_text(text: str) -> float:
    """Mapeia o texto para um valor em [0, 1) pelos 64 primeiros bits do SHA-256."""
    digest = hashlib.sha256(text.encode("utf-8", errors="surrogatepass")).digest()
    return round(int.from_bytes(digest[:8], "big") / 2**64, _PRECISION)


def interval_around(score: float) -> Interval:
    """Faixa de ±HALF_WIDTH em torno do score, limitada a [0, 1]."""
    low = round(max(0.0, score - HALF_WIDTH), _PRECISION)
    high = round(min(1.0, score + HALF_WIDTH), _PRECISION)
    return Interval(low=low, high=high)


class StubDetector:
    """Implementa `Detector` com score determinístico."""

    model_id = STUB_MODEL_ID

    def detect_text(self, text: str) -> DetectionResult:
        score = score_from_text(text)
        return DetectionResult(
            score=score,
            interval=interval_around(score),
            method="stub",
            model_id=self.model_id,
            media_type="text",
            disclaimer=DISCLAIMER,
        )
