"""Configuração do serviço local, lida do ambiente (F1-T02).

O app de bandeja define `AIDT_PORT` e `AIDT_TOKEN` a cada execução. Não há arquivo `.env`:
segredo nunca fica em disco versionado. O host é fixo em `127.0.0.1`; qualquer outro valor
é recusado na validação.
"""

from typing import Final, Literal

from pydantic import Field, SecretStr, field_validator
from pydantic_settings import BaseSettings, SettingsConfigDict

LOOPBACK_HOST: Final = "127.0.0.1"
DEFAULT_PORT: Final = 8765


class Settings(BaseSettings):
    """Parâmetros de execução do serviço. Falha na validação impede o start."""

    model_config = SettingsConfigDict(extra="ignore", populate_by_name=False)

    token: SecretStr = Field(validation_alias="AIDT_TOKEN")
    port: int = Field(default=DEFAULT_PORT, ge=1, le=65535, validation_alias="AIDT_PORT")
    host: Literal["127.0.0.1"] = Field(default=LOOPBACK_HOST, validation_alias="AIDT_HOST")

    @field_validator("token")
    @classmethod
    def _token_not_blank(cls, value: SecretStr) -> SecretStr:
        if not value.get_secret_value().strip():
            raise ValueError("AIDT_TOKEN não pode ser vazio")
        return value


def load_settings() -> Settings:
    """Lê a configuração do ambiente do processo. Levanta `ValidationError` se for inválida."""
    return Settings()  # type: ignore[call-arg]
