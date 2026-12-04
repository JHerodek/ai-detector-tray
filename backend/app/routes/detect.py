"""Endpoints de detecção. Não importam bibliotecas de ML: usam só o Protocol `Detector`."""

from typing import Annotated

from fastapi import APIRouter, Depends

from app.detectors.base import Detector
from app.detectors.stub import StubDetector
from app.errors import ProblemError
from app.schemas import DetectionResult, TextDetectRequest

MAX_TEXT_CHARS = 50_000

router = APIRouter(prefix="/v1/detect")


def get_text_detector() -> Detector:
    """Ponto de injeção do detector de texto. Testes trocam por um double."""
    return StubDetector()


@router.post(
    "/text",
    response_model=DetectionResult,
    response_model_exclude_none=True,
)
def detect_text(
    request: TextDetectRequest,
    detector: Annotated[Detector, Depends(get_text_detector)],
) -> DetectionResult:
    """Estima a chance de o texto ter sido gerado por IA. O texto não é guardado."""
    if len(request.text) > MAX_TEXT_CHARS:
        raise ProblemError(
            413,
            "payload-too-large",
            "Texto grande demais",
            f"O texto pode ter no máximo {MAX_TEXT_CHARS} caracteres.",
        )
    return detector.detect_text(request.text)
