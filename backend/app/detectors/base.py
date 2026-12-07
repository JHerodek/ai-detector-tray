"""Contrato comum a todos os detectores."""

from typing import Protocol

from app.schemas import DetectionResult


class Detector(Protocol):
    """Um detector estima a chance de um texto ter sido gerado por IA.

    Implementações não devem registrar nem persistir o texto recebido.
    """

    model_id: str

    def detect_text(self, text: str) -> DetectionResult:
        """Retorna a estimativa com faixa de incerteza e aviso preenchidos."""
        ...
