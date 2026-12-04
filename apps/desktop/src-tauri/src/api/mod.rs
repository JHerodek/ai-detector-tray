//! Cliente HTTP do serviço Python local.
//!
//! Regras (ver `.claude/rules/api-conventions.md`):
//! - só fala com `127.0.0.1`; o host não é parâmetro, então não há como apontar para outro;
//! - `Authorization: Bearer <token>` em tudo, menos `/v1/health`;
//! - erros vêm em `application/problem+json` e viram `ApiError`;
//! - nenhum redirecionamento nem proxy do sistema, para o token não sair do PC.

pub mod types;

use std::fmt;
use std::time::Duration;

use reqwest::{Client, RequestBuilder, StatusCode, redirect::Policy};
use thiserror::Error;

use self::types::{DetectionResult, ProblemDetails, TextDetectRequest};

/// Host fixo do serviço local. Nunca `0.0.0.0`.
const LOCAL_HOST: &str = "127.0.0.1";
/// Tempo máximo de uma chamada de detecção, do envio até o fim da resposta.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);
const HEALTH_PATH: &str = "/v1/health";
const DETECT_TEXT_PATH: &str = "/v1/detect/text";
const UNSUPPORTED_LANGUAGE_SLUG: &str = "unsupported-language";

/// Falhas do cliente. As mensagens são fixas: nunca incluem texto, caminho ou token.
#[derive(Debug, Error)]
pub enum ApiError {
    /// Não foi possível conectar em `127.0.0.1:<porta>` (serviço parado ou porta errada).
    #[error("the local service is unreachable")]
    Unreachable,
    /// O serviço não respondeu dentro do tempo limite.
    #[error("the local service did not answer in time")]
    Timeout,
    /// Falha de transporte que não é conexão nem tempo limite.
    #[error("transport error talking to the local service")]
    Transport,
    /// Não foi possível montar o cliente HTTP local.
    #[error("could not build the local HTTP client")]
    ClientBuild,
    /// 401: o token da sessão não confere.
    #[error("the local service rejected the session token")]
    Unauthorized(ProblemDetails),
    /// 413: o conteúdo enviado passa do limite do serviço.
    #[error("the content is larger than the local service accepts")]
    PayloadTooLarge(ProblemDetails),
    /// 422 com `type` `.../unsupported-language`.
    #[error("the language is not supported")]
    UnsupportedLanguage(ProblemDetails),
    /// Qualquer outro erro HTTP do serviço.
    #[error("the local service returned HTTP {status}")]
    Service {
        status: u16,
        problem: ProblemDetails,
    },
    /// Resposta 2xx que não confere com o contrato `DetectionResult`.
    #[error("the local service returned an invalid response")]
    InvalidResponse,
}

/// Cliente do serviço local. Clonar é barato (compartilha o pool de conexões).
#[derive(Clone)]
pub struct ApiClient {
    http: Client,
    base_url: String,
    token: String,
}

// Debug manual para o token nunca aparecer em log ou mensagem de erro.
impl fmt::Debug for ApiClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ApiClient")
            .field("base_url", &self.base_url)
            .field("token", &"<redacted>")
            .finish_non_exhaustive()
    }
}

impl ApiClient {
    /// Cliente para `http://127.0.0.1:<port>` com o tempo limite padrão.
    ///
    /// # Errors
    /// Retorna `ApiError::ClientBuild` se o cliente HTTP não puder ser criado.
    pub fn new(port: u16, token: impl Into<String>) -> Result<Self, ApiError> {
        Self::with_timeout(port, token, DEFAULT_TIMEOUT)
    }

    /// Como `new`, com tempo limite próprio.
    ///
    /// # Errors
    /// Retorna `ApiError::ClientBuild` se o cliente HTTP não puder ser criado.
    pub fn with_timeout(
        port: u16,
        token: impl Into<String>,
        timeout: Duration,
    ) -> Result<Self, ApiError> {
        let http = Client::builder()
            .timeout(timeout)
            .no_proxy()
            .redirect(Policy::none())
            .build()
            .map_err(|_| ApiError::ClientBuild)?;
        Ok(Self {
            http,
            base_url: format!("http://{LOCAL_HOST}:{port}"),
            token: token.into(),
        })
    }

    /// `GET /v1/health`. Sem token; só confirma que o serviço responde com sucesso.
    ///
    /// # Errors
    /// Erros de conexão, tempo limite ou HTTP de erro do serviço.
    pub async fn health(&self) -> Result<(), ApiError> {
        let request = self.http.get(self.url(HEALTH_PATH));
        self.execute(request).await.map(|_| ())
    }

    /// `POST /v1/detect/text`. Devolve a estimativa já conferida contra o contrato.
    ///
    /// # Errors
    /// Ver `ApiError`: 401, 413, 422 de idioma, outros HTTP, tempo limite, conexão
    /// ou resposta que não confere com `DetectionResult`.
    pub async fn detect_text(&self, text: &str) -> Result<DetectionResult, ApiError> {
        let request = self
            .http
            .post(self.url(DETECT_TEXT_PATH))
            .bearer_auth(&self.token)
            .json(&TextDetectRequest { text });
        let body = self.execute(request).await?;
        parse_detection(&body)
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }

    /// Envia a requisição e devolve o corpo se o status for 2xx; senão, mapeia o erro.
    async fn execute(&self, request: RequestBuilder) -> Result<Vec<u8>, ApiError> {
        let response = request.send().await.map_err(map_transport_error)?;
        let status = response.status();
        let body = response.bytes().await.map_err(map_transport_error)?;
        if status.is_success() {
            Ok(body.to_vec())
        } else {
            Err(error_from_response(status, &body))
        }
    }
}

fn map_transport_error(error: reqwest::Error) -> ApiError {
    if error.is_timeout() {
        ApiError::Timeout
    } else if error.is_connect() {
        ApiError::Unreachable
    } else {
        ApiError::Transport
    }
}

fn parse_detection(body: &[u8]) -> Result<DetectionResult, ApiError> {
    let result: DetectionResult =
        serde_json::from_slice(body).map_err(|_| ApiError::InvalidResponse)?;
    if result.is_consistent() {
        Ok(result)
    } else {
        Err(ApiError::InvalidResponse)
    }
}

/// Converte uma resposta de erro em `ApiError`. Usa o status HTTP como fonte de verdade.
/// Se o corpo não for problem+json válido, monta um problema genérico sem detalhes.
fn error_from_response(status: StatusCode, body: &[u8]) -> ApiError {
    let code = status.as_u16();
    let problem =
        serde_json::from_slice::<ProblemDetails>(body).unwrap_or_else(|_| fallback_problem(status));
    match code {
        401 => ApiError::Unauthorized(problem),
        413 => ApiError::PayloadTooLarge(problem),
        422 if problem.slug() == UNSUPPORTED_LANGUAGE_SLUG => {
            ApiError::UnsupportedLanguage(problem)
        }
        _ => ApiError::Service {
            status: code,
            problem,
        },
    }
}

fn fallback_problem(status: StatusCode) -> ProblemDetails {
    ProblemDetails {
        problem_type: "about:blank".to_owned(),
        title: status.canonical_reason().unwrap_or("Error").to_owned(),
        status: status.as_u16(),
        detail: String::new(),
    }
}
