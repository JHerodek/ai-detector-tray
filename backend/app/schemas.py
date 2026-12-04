"""Contratos de entrada e saída do serviço local.

`DetectionResult` é a fonte de verdade; os tipos Rust e TS espelham este arquivo
(ver `.claude/rules/api-conventions.md`). Mudar aqui é mudar o contrato.
"""

from typing import Annotated, Literal, Self

from pydantic import BaseModel, ConfigDict, Field, model_validator

Method = Literal["c2pa", "model", "model+translation", "stub"]
MediaType = Literal["text", "image", "video"]
Unit = Annotated[float, Field(ge=0.0, le=1.0)]


class Interval(BaseModel):
    """Faixa de incerteza da estimativa, em [0, 1]."""

    model_config = ConfigDict(frozen=True)

    low: Unit
    high: Unit

    @model_validator(mode="after")
    def _check_order(self) -> Self:
        if self.low > self.high:
            raise ValueError("interval.low must not exceed interval.high")
        return self


class DetectionResult(BaseModel):
    """Resultado de uma estimativa. A porcentagem sempre vem acompanhada da faixa e do aviso."""

    model_config = ConfigDict(frozen=True)

    score: Unit
    interval: Interval
    method: Method
    model_id: str
    media_type: MediaType
    language: str | None = None
    disclaimer: str

    @model_validator(mode="after")
    def _check_score_in_interval(self) -> Self:
        if not self.interval.low <= self.score <= self.interval.high:
            raise ValueError("score must lie within interval")
        return self


class TextDetectRequest(BaseModel):
    """Corpo de `POST /v1/detect/text`. O limite de tamanho é checado na rota (413)."""

    model_config = ConfigDict(extra="forbid")

    text: str = Field(min_length=1)
