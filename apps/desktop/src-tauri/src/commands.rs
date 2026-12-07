//! Comandos Tauri da janela de texto (F1-T06).
//!
//! A lógica pura (validação e truncamento do texto, mapeamento de erros) e a
//! orquestração com o cliente (`analyze_with`) ficam aqui, testáveis sem janela.
//! O handler `analyze_text` só junta o estado do app, o cliente e o tooltip.
//!
//! Privacidade: o texto não é gravado nem logado. Erros voltam como um `kind` fixo;
//! a UI traduz esse `kind` para pt-BR.

use std::future::Future;

use serde::Serialize;
use tauri::{AppHandle, State};
use tokio::sync::Mutex;

use crate::api::types::{DetectionResult, Method};
use crate::api::{ApiClient, ApiError};
use crate::result_format::{DetectionSummary, format_tooltip};
use crate::service::{LocalService, ProcessRunner, ServiceError, dev_launch_from_env};
use crate::tray;

/// Limite de caracteres aceito pelo serviço (`MAX_TEXT_CHARS` em `backend/app/routes/detect.py`).
pub const MAX_TEXT_CHARS: usize = 50_000;

/// Motivo de falha de um comando. Os valores viram `kind` na UI (`i18n/pt-BR.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandErrorKind {
    /// Texto vazio ou só com espaços.
    EmptyText,
    /// Serviço parado, inalcançável, com token recusado ou com erro interno.
    ServiceUnavailable,
    /// O serviço não respondeu a tempo.
    Timeout,
    /// O serviço recusou o tamanho do texto.
    TooLarge,
    /// O serviço não detecta o idioma do texto.
    UnsupportedLanguage,
    /// Resposta do serviço fora do contrato.
    InvalidResponse,
}

/// Resultado de uma análise, pronto para a janela. Frações em `[0, 1]`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisView {
    pub score: f64,
    pub low: f64,
    pub high: f64,
    pub method: Method,
    /// `true` se o texto passou de `MAX_TEXT_CHARS` e só o início foi analisado.
    pub truncated: bool,
}

impl AnalysisView {
    fn from_result(result: &DetectionResult, truncated: bool) -> Self {
        Self {
            score: result.score,
            low: result.interval.low,
            high: result.interval.high,
            method: result.method,
            truncated,
        }
    }

    /// Resumo usado pelo tooltip da bandeja.
    #[must_use]
    pub fn summary(&self) -> DetectionSummary {
        DetectionSummary {
            score: self.score,
            low: self.low,
            high: self.high,
        }
    }
}

/// Texto que será enviado ao serviço, já limitado a `MAX_TEXT_CHARS` caracteres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedText {
    pub text: String,
    pub truncated: bool,
}

/// Valida o texto e corta no limite de caracteres. Não recusa texto grande: a
/// decisão do dono é analisar só o início e avisar.
///
/// # Errors
/// Retorna `CommandErrorKind::EmptyText` se o texto for vazio ou só com espaços.
pub fn prepare_text(input: &str) -> Result<PreparedText, CommandErrorKind> {
    if input.trim().is_empty() {
        return Err(CommandErrorKind::EmptyText);
    }
    // `char_indices` devolve fronteiras de caractere, então o corte nunca quebra UTF-8.
    match input.char_indices().nth(MAX_TEXT_CHARS) {
        Some((cut, _)) => Ok(PreparedText {
            text: input[..cut].to_owned(),
            truncated: true,
        }),
        None => Ok(PreparedText {
            text: input.to_owned(),
            truncated: false,
        }),
    }
}

/// Converte erros do cliente HTTP no `kind` que a janela entende.
#[must_use]
pub fn map_api_error(error: &ApiError) -> CommandErrorKind {
    match error {
        ApiError::Timeout => CommandErrorKind::Timeout,
        ApiError::PayloadTooLarge(_) => CommandErrorKind::TooLarge,
        ApiError::UnsupportedLanguage(_) => CommandErrorKind::UnsupportedLanguage,
        ApiError::InvalidResponse => CommandErrorKind::InvalidResponse,
        ApiError::Unreachable
        | ApiError::Transport
        | ApiError::ClientBuild
        | ApiError::Unauthorized(_)
        | ApiError::Service { .. } => CommandErrorKind::ServiceUnavailable,
    }
}

/// Fonte do cliente do serviço. Em produção é o `AppService`; nos testes, um falso.
pub trait ClientSource: Sync {
    /// Cliente pronto para uso, com o serviço iniciado se preciso.
    fn client(&self) -> impl Future<Output = Result<ApiClient, CommandErrorKind>> + Send;
}

/// Caso de uso: valida, envia e devolve o resultado. Não mexe na bandeja.
///
/// # Errors
/// Ver `CommandErrorKind`. Texto vazio não chega a consultar a fonte do cliente.
pub async fn analyze_with<S: ClientSource>(
    source: &S,
    input: &str,
) -> Result<AnalysisView, CommandErrorKind> {
    let prepared = prepare_text(input)?;
    let client = source.client().await?;
    let result = client
        .detect_text(&prepared.text)
        .await
        .map_err(|error| map_api_error(&error))?;
    Ok(AnalysisView::from_result(&result, prepared.truncated))
}

/// Serviço local compartilhado com a janela. Um único processo por execução do app.
pub struct AppService(Mutex<LocalService<ProcessRunner>>);

impl AppService {
    /// Serviço configurado pelo ambiente (`AIDT_BACKEND_DIR` ou o padrão de debug).
    #[must_use]
    pub fn from_env() -> Self {
        Self(Mutex::new(LocalService::new(
            ProcessRunner,
            dev_launch_from_env(),
        )))
    }

    /// Inicia o serviço se ainda não estiver rodando.
    ///
    /// # Errors
    /// Ver `ServiceError`.
    pub async fn start(&self) -> Result<(), ServiceError> {
        self.0.lock().await.start().await
    }

    /// Para o serviço. Chamado na saída do app, fora do runtime assíncrono.
    pub fn stop_blocking(&self) {
        tauri::async_runtime::block_on(async { self.0.lock().await.stop() });
    }
}

impl ClientSource for AppService {
    async fn client(&self) -> Result<ApiClient, CommandErrorKind> {
        let mut service = self.0.lock().await;
        // `start` é idempotente: se o serviço já roda, não faz nada; se caiu, tenta de novo.
        service
            .start()
            .await
            .map_err(|_| CommandErrorKind::ServiceUnavailable)?;
        let session = service
            .session()
            .ok_or(CommandErrorKind::ServiceUnavailable)?;
        ApiClient::new(session.port, session.token.clone()).map_err(|error| map_api_error(&error))
    }
}

/// Analisa um texto colado ou arrastado e atualiza o tooltip da bandeja.
#[tauri::command]
pub async fn analyze_text(
    app: AppHandle,
    service: State<'_, AppService>,
    text: String,
) -> Result<AnalysisView, CommandErrorKind> {
    let view = analyze_with(service.inner(), &text).await?;
    // Falha ao atualizar o tooltip não é fatal: o resultado segue na janela.
    let _ = tray::set_tooltip(&app, &format_tooltip(&view.summary()));
    Ok(view)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::json;
    use wiremock::matchers::{body_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    /// Fonte de cliente falsa: devolve um cliente apontando para o wiremock.
    struct FakeSource(Option<ApiClient>);

    impl ClientSource for FakeSource {
        async fn client(&self) -> Result<ApiClient, CommandErrorKind> {
            self.0.clone().ok_or(CommandErrorKind::ServiceUnavailable)
        }
    }

    const TOKEN: &str = "token-de-teste";

    fn detection_body(score: f64, low: f64, high: f64) -> serde_json::Value {
        json!({
            "score": score,
            "interval": { "low": low, "high": high },
            "method": "stub",
            "model_id": "stub",
            "media_type": "text",
            "language": "pt",
            "disclaimer": "Estimativa, não prova."
        })
    }

    async fn server_with(response: ResponseTemplate) -> (MockServer, FakeSource) {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/detect/text"))
            .and(header("authorization", format!("Bearer {TOKEN}").as_str()))
            .respond_with(response)
            .mount(&server)
            .await;
        let client = ApiClient::new(server.address().port(), TOKEN).expect("client builds");
        (server, FakeSource(Some(client)))
    }

    #[test]
    fn texto_vazio_ou_so_com_espacos_e_recusado() {
        assert_eq!(prepare_text(""), Err(CommandErrorKind::EmptyText));
        assert_eq!(prepare_text("  \n\t "), Err(CommandErrorKind::EmptyText));
    }

    #[test]
    fn texto_no_limite_nao_e_truncado() {
        let texto = "a".repeat(MAX_TEXT_CHARS);
        let prepared = prepare_text(&texto).expect("texto válido");
        assert!(!prepared.truncated);
        assert_eq!(prepared.text, texto);
    }

    #[test]
    fn texto_acima_do_limite_e_cortado_em_caracteres() {
        let texto = "é".repeat(MAX_TEXT_CHARS + 1);
        let prepared = prepare_text(&texto).expect("texto válido");
        assert!(prepared.truncated);
        assert_eq!(prepared.text.chars().count(), MAX_TEXT_CHARS);
        assert!(prepared.text.chars().all(|c| c == 'é'));
    }

    #[test]
    fn erros_do_cliente_viram_kinds_da_janela() {
        assert_eq!(map_api_error(&ApiError::Timeout), CommandErrorKind::Timeout);
        assert_eq!(
            map_api_error(&ApiError::Unreachable),
            CommandErrorKind::ServiceUnavailable
        );
        assert_eq!(
            map_api_error(&ApiError::InvalidResponse),
            CommandErrorKind::InvalidResponse
        );
    }

    #[tokio::test]
    async fn analise_devolve_resultado_e_envia_o_texto() {
        let texto = "Um texto qualquer para análise.";
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/detect/text"))
            .and(header("authorization", format!("Bearer {TOKEN}").as_str()))
            .and(body_json(json!({ "text": texto })))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(detection_body(0.62, 0.45, 0.78)),
            )
            .mount(&server)
            .await;
        let client = ApiClient::new(server.address().port(), TOKEN).expect("client builds");

        let view = analyze_with(&FakeSource(Some(client)), texto)
            .await
            .expect("análise ok");

        assert_eq!(view.score, 0.62);
        assert_eq!(view.low, 0.45);
        assert_eq!(view.high, 0.78);
        assert_eq!(view.method, Method::Stub);
        assert!(!view.truncated);
    }

    #[tokio::test]
    async fn texto_grande_e_enviado_truncado_e_sinalizado() {
        let texto = "a".repeat(MAX_TEXT_CHARS + 10);
        let inicio = "a".repeat(MAX_TEXT_CHARS);
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/detect/text"))
            .and(body_json(json!({ "text": inicio })))
            .respond_with(ResponseTemplate::new(200).set_body_json(detection_body(0.5, 0.35, 0.65)))
            .mount(&server)
            .await;
        let client = ApiClient::new(server.address().port(), TOKEN).expect("client builds");

        let view = analyze_with(&FakeSource(Some(client)), &texto)
            .await
            .expect("análise ok");

        assert!(view.truncated);
    }

    #[tokio::test]
    async fn texto_vazio_nao_consulta_o_cliente() {
        let source = FakeSource(None);
        let result = analyze_with(&source, "   ").await;
        assert_eq!(result, Err(CommandErrorKind::EmptyText));
    }

    #[tokio::test]
    async fn falha_da_fonte_do_cliente_e_repassada() {
        let result = analyze_with(&FakeSource(None), "texto").await;
        assert_eq!(result, Err(CommandErrorKind::ServiceUnavailable));
    }

    #[tokio::test]
    async fn token_recusado_vira_servico_indisponivel() {
        let response = ResponseTemplate::new(401).set_body_json(json!({
            "type": "https://aidt.local/problems/unauthorized",
            "title": "Unauthorized",
            "status": 401,
            "detail": ""
        }));
        let (_server, source) = server_with(response).await;
        let result = analyze_with(&source, "texto").await;
        assert_eq!(result, Err(CommandErrorKind::ServiceUnavailable));
    }

    #[tokio::test]
    async fn idioma_nao_suportado_vira_kind_proprio() {
        let response = ResponseTemplate::new(422).set_body_json(json!({
            "type": "https://aidt.local/problems/unsupported-language",
            "title": "Unsupported language",
            "status": 422,
            "detail": ""
        }));
        let (_server, source) = server_with(response).await;
        let result = analyze_with(&source, "texto").await;
        assert_eq!(result, Err(CommandErrorKind::UnsupportedLanguage));
    }

    #[tokio::test]
    async fn resposta_fora_do_contrato_vira_invalid_response() {
        let response = ResponseTemplate::new(200).set_body_json(json!({ "score": 2.0 }));
        let (_server, source) = server_with(response).await;
        let result = analyze_with(&source, "texto").await;
        assert_eq!(result, Err(CommandErrorKind::InvalidResponse));
    }

    #[tokio::test]
    async fn demora_do_servico_vira_timeout() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_delay(Duration::from_secs(2))
                    .set_body_json(detection_body(0.5, 0.35, 0.65)),
            )
            .mount(&server)
            .await;
        let client =
            ApiClient::with_timeout(server.address().port(), TOKEN, Duration::from_millis(100))
                .expect("client builds");

        let result = analyze_with(&FakeSource(Some(client)), "texto").await;
        assert_eq!(result, Err(CommandErrorKind::Timeout));
    }

    #[test]
    fn resumo_do_tooltip_tem_faixa_e_estimativa() {
        let view = AnalysisView {
            score: 0.62,
            low: 0.45,
            high: 0.78,
            method: Method::Model,
            truncated: false,
        };
        let texto = format_tooltip(&view.summary());
        assert_eq!(texto, "IA: 62% (45–78%) · estimativa");
    }
}
