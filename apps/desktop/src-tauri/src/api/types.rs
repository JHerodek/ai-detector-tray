//! Tipos do contrato do serviço local, espelhando `backend/app/schemas.py` e
//! `backend/app/errors.py` (ver `.claude/rules/api-conventions.md`).
//!
//! `DetectionResult` no Python é a fonte de verdade; qualquer mudança lá precisa
//! de mudança aqui no mesmo PR.

use serde::{Deserialize, Serialize};

/// Método que produziu a estimativa. Espelha `Method` do schema Python.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Method {
    #[serde(rename = "c2pa")]
    C2pa,
    #[serde(rename = "model")]
    Model,
    #[serde(rename = "model+translation")]
    ModelWithTranslation,
    #[serde(rename = "stub")]
    Stub,
}

/// Tipo de mídia analisada. Espelha `MediaType` do schema Python.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaType {
    Text,
    Image,
    Video,
}

/// Faixa de incerteza, em `[0, 1]`. Espelha `Interval`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Interval {
    pub low: f64,
    pub high: f64,
}

/// Resultado de uma estimativa. Espelha `DetectionResult`.
///
/// A porcentagem nunca aparece sem `interval` e `disclaimer`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DetectionResult {
    pub score: f64,
    pub interval: Interval,
    pub method: Method,
    pub model_id: String,
    pub media_type: MediaType,
    /// Só aparece para texto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    pub disclaimer: String,
}

impl DetectionResult {
    /// Confere as invariantes do schema Python: valores em `[0, 1]`,
    /// `low <= high` e `low <= score <= high`.
    ///
    /// Retorna `false` se algo falhar; o cliente trata isso como resposta inválida.
    #[must_use]
    pub fn is_consistent(&self) -> bool {
        let in_unit = |value: f64| (0.0..=1.0).contains(&value);
        in_unit(self.score)
            && in_unit(self.interval.low)
            && in_unit(self.interval.high)
            && self.interval.low <= self.interval.high
            && self.interval.low <= self.score
            && self.score <= self.interval.high
    }
}

/// Corpo de `POST /v1/detect/text`. Espelha `TextDetectRequest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TextDetectRequest<'a> {
    pub text: &'a str,
}

/// Erro em `application/problem+json` (RFC 9457). Espelha `problem_response`.
///
/// `detail` vem do serviço, que não ecoa conteúdo do usuário; mesmo assim
/// não deve ir para log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProblemDetails {
    #[serde(rename = "type")]
    pub problem_type: String,
    pub title: String,
    pub status: u16,
    pub detail: String,
}

impl ProblemDetails {
    /// Último segmento do `type`, por exemplo `unsupported-language` ou `payload-too-large`.
    #[must_use]
    pub fn slug(&self) -> &str {
        self.problem_type.rsplit('/').next().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::{DetectionResult, Interval, MediaType, Method};

    fn sample(score: f64, low: f64, high: f64) -> DetectionResult {
        DetectionResult {
            score,
            interval: Interval { low, high },
            method: Method::Model,
            model_id: "m".to_owned(),
            media_type: MediaType::Text,
            language: None,
            disclaimer: "Estimativa".to_owned(),
        }
    }

    #[test]
    fn aceita_score_dentro_da_faixa() {
        assert!(sample(0.62, 0.45, 0.78).is_consistent());
        assert!(sample(0.0, 0.0, 0.0).is_consistent());
        assert!(sample(1.0, 1.0, 1.0).is_consistent());
    }

    #[test]
    fn recusa_score_fora_da_faixa() {
        assert!(!sample(0.9, 0.45, 0.78).is_consistent());
        assert!(!sample(0.1, 0.45, 0.78).is_consistent());
    }

    #[test]
    fn recusa_faixa_invertida_ou_fora_de_zero_um() {
        assert!(!sample(0.5, 0.8, 0.4).is_consistent());
        assert!(!sample(1.2, 0.5, 1.2).is_consistent());
        assert!(!sample(-0.1, -0.1, 0.5).is_consistent());
    }

    #[test]
    fn method_usa_os_nomes_do_contrato() {
        let json = serde_json::to_string(&Method::ModelWithTranslation).expect("serializes");
        assert_eq!(json, "\"model+translation\"");
    }
}
