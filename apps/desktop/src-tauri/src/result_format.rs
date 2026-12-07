//! Formatação pura do resultado para o usuário. Não depende de Tauri nem de janela.

/// Subconjunto mínimo do `DetectionResult` (`backend/app/schemas.py`), com valores em [0, 1].
///
/// PROVISÓRIO: a F1-T04 troca este tipo pelo espelho completo em `api/types.rs`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DetectionSummary {
    pub score: f64,
    pub low: f64,
    pub high: f64,
}

/// Texto do tooltip da bandeja: `IA: 62% (45–78%) · estimativa`.
///
/// A faixa e a palavra "estimativa" são sempre incluídas (regra invariável do projeto).
#[cfg_attr(not(test), allow(dead_code))] // usado a partir da F1-T04, quando chegarem resultados
pub fn format_tooltip(result: &DetectionSummary) -> String {
    let score = to_percent(result.score);
    let low = to_percent(result.low);
    let high = to_percent(result.high);
    format!("IA: {score}% ({low}–{high}%) · estimativa")
}

/// Converte uma fração em porcentagem inteira, arredondando e limitando a 0..=100.
fn to_percent(fraction: f64) -> u8 {
    // Após o clamp o valor está em [0, 100], então a conversão não trunca nem estoura.
    (fraction.clamp(0.0, 1.0) * 100.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::{DetectionSummary, format_tooltip, to_percent};

    fn summary(score: f64, low: f64, high: f64) -> DetectionSummary {
        DetectionSummary { score, low, high }
    }

    #[test]
    fn formata_com_faixa_e_estimativa() {
        let texto = format_tooltip(&summary(0.62, 0.45, 0.78));
        assert_eq!(texto, "IA: 62% (45–78%) · estimativa");
    }

    #[test]
    fn sempre_contem_faixa_e_palavra_estimativa() {
        for (score, low, high) in [(0.0, 0.0, 0.15), (0.5, 0.35, 0.65), (1.0, 0.85, 1.0)] {
            let texto = format_tooltip(&summary(score, low, high));
            assert!(texto.contains('–'), "sem faixa: {texto}");
            assert!(texto.contains("estimativa"), "sem 'estimativa': {texto}");
        }
    }

    #[test]
    fn arredonda_para_o_inteiro_mais_proximo() {
        assert_eq!(to_percent(0.624), 62);
        assert_eq!(to_percent(0.626), 63);
        assert_eq!(to_percent(0.5), 50);
    }

    #[test]
    fn limita_valores_fora_do_intervalo() {
        assert_eq!(to_percent(-0.1), 0);
        assert_eq!(to_percent(1.2), 100);
    }
}
