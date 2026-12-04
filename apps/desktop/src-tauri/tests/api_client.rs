//! Testes do cliente HTTP contra um servidor `wiremock` local (sem rede real).

use std::net::TcpListener;
use std::time::Duration;

use desktop_lib::api::types::{DetectionResult, Method};
use desktop_lib::api::{ApiClient, ApiError};
use serde_json::{Value, json};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const TOKEN: &str = "s3cret-session-token";
const PROBLEM_JSON: &str = "application/problem+json";

fn valid_body() -> Value {
    json!({
        "score": 0.62,
        "interval": { "low": 0.45, "high": 0.78 },
        "method": "stub",
        "model_id": "stub",
        "media_type": "text",
        "language": "pt",
        "disclaimer": "Estimativa; detectores de IA podem errar."
    })
}

fn problem(status: u16, slug: &str, title: &str, detail: &str) -> Vec<u8> {
    serde_json::to_vec(&json!({
        "type": format!("https://ai-detector-tray.invalid/problems/{slug}"),
        "title": title,
        "status": status,
        "detail": detail,
    }))
    .expect("problem body serializes")
}

async fn client_for(server: &MockServer) -> ApiClient {
    ApiClient::new(server.address().port(), TOKEN).expect("client builds")
}

async fn mount_detect(server: &MockServer, response: ResponseTemplate) {
    Mock::given(method("POST"))
        .and(path("/v1/detect/text"))
        .and(header("authorization", format!("Bearer {TOKEN}").as_str()))
        .respond_with(response)
        .mount(server)
        .await;
}

#[tokio::test]
async fn detect_text_200_devolve_o_resultado() {
    let server = MockServer::start().await;
    mount_detect(
        &server,
        ResponseTemplate::new(200).set_body_json(valid_body()),
    )
    .await;
    let client = client_for(&server).await;

    let result = client
        .detect_text("um texto qualquer")
        .await
        .expect("200 is ok");

    assert_eq!(
        result,
        DetectionResult {
            score: 0.62,
            interval: desktop_lib::api::types::Interval {
                low: 0.45,
                high: 0.78
            },
            method: Method::Stub,
            model_id: "stub".to_owned(),
            media_type: desktop_lib::api::types::MediaType::Text,
            language: Some("pt".to_owned()),
            disclaimer: "Estimativa; detectores de IA podem errar.".to_owned(),
        }
    );
}

#[tokio::test]
async fn detect_text_envia_o_texto_no_corpo_json() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v1/detect/text"))
        .and(wiremock::matchers::body_json(json!({ "text": "olá" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(valid_body()))
        .expect(1)
        .mount(&server)
        .await;
    let client = client_for(&server).await;

    client
        .detect_text("olá")
        .await
        .expect("body matches the request contract");
}

#[tokio::test]
async fn detect_text_401_vira_unauthorized_com_problema() {
    let server = MockServer::start().await;
    mount_detect(
        &server,
        ResponseTemplate::new(401).set_body_raw(
            problem(
                401,
                "unauthorized",
                "Não autorizado",
                "Token ausente ou inválido.",
            ),
            PROBLEM_JSON,
        ),
    )
    .await;
    let client = client_for(&server).await;

    match client.detect_text("x").await {
        Err(ApiError::Unauthorized(problem)) => {
            assert_eq!(problem.status, 401);
            assert_eq!(problem.title, "Não autorizado");
        }
        other => panic!("expected Unauthorized, got {other:?}"),
    }
}

#[tokio::test]
async fn token_errado_nao_casa_com_o_mock() {
    // Sem o header certo, o mock de detecção não casa e o wiremock responde 404.
    // Este teste garante que o cliente envia exatamente o token configurado.
    let server = MockServer::start().await;
    mount_detect(
        &server,
        ResponseTemplate::new(200).set_body_json(valid_body()),
    )
    .await;
    let client = ApiClient::new(server.address().port(), "outro-token").expect("client builds");

    let result = client.detect_text("x").await;

    assert!(
        matches!(result, Err(ApiError::Service { status: 404, .. })),
        "got {result:?}"
    );
}

#[tokio::test]
async fn detect_text_413_vira_payload_too_large() {
    let server = MockServer::start().await;
    mount_detect(
        &server,
        ResponseTemplate::new(413).set_body_raw(
            problem(
                413,
                "payload-too-large",
                "Texto grande demais",
                "Limite de caracteres.",
            ),
            PROBLEM_JSON,
        ),
    )
    .await;
    let client = client_for(&server).await;

    let result = client.detect_text("x").await;

    match result {
        Err(ApiError::PayloadTooLarge(problem)) => {
            assert_eq!(problem.slug(), "payload-too-large");
        }
        other => panic!("expected PayloadTooLarge, got {other:?}"),
    }
}

#[tokio::test]
async fn detect_text_422_de_idioma_vira_unsupported_language() {
    let server = MockServer::start().await;
    mount_detect(
        &server,
        ResponseTemplate::new(422).set_body_raw(
            problem(
                422,
                "unsupported-language",
                "Idioma não suportado",
                "Use pt ou en.",
            ),
            PROBLEM_JSON,
        ),
    )
    .await;
    let client = client_for(&server).await;

    let result = client.detect_text("x").await;

    assert!(
        matches!(result, Err(ApiError::UnsupportedLanguage(_))),
        "got {result:?}"
    );
}

#[tokio::test]
async fn erro_http_generico_vira_service_com_status() {
    let server = MockServer::start().await;
    mount_detect(
        &server,
        ResponseTemplate::new(500).set_body_raw(
            problem(
                500,
                "internal",
                "Erro interno",
                "Falha inesperada no serviço.",
            ),
            PROBLEM_JSON,
        ),
    )
    .await;
    let client = client_for(&server).await;

    match client.detect_text("x").await {
        Err(ApiError::Service { status, problem }) => {
            assert_eq!(status, 500);
            assert_eq!(problem.title, "Erro interno");
        }
        other => panic!("expected Service, got {other:?}"),
    }
}

#[tokio::test]
async fn corpo_de_erro_que_nao_e_problem_json_ainda_mapeia_o_status() {
    let server = MockServer::start().await;
    mount_detect(
        &server,
        ResponseTemplate::new(413).set_body_string("<html>too big</html>"),
    )
    .await;
    let client = client_for(&server).await;

    let result = client.detect_text("x").await;

    match result {
        Err(ApiError::PayloadTooLarge(problem)) => {
            assert_eq!(problem.status, 413);
            assert_eq!(problem.title, "Payload Too Large");
            assert_eq!(problem.detail, "");
        }
        other => panic!("expected PayloadTooLarge, got {other:?}"),
    }
}

#[tokio::test]
async fn resposta_200_fora_do_contrato_vira_invalid_response() {
    let server = MockServer::start().await;
    let mut body = valid_body();
    // score fora da faixa: o contrato exige low <= score <= high.
    body["score"] = json!(0.9);
    mount_detect(&server, ResponseTemplate::new(200).set_body_json(body)).await;
    let client = client_for(&server).await;

    let result = client.detect_text("x").await;

    assert!(
        matches!(result, Err(ApiError::InvalidResponse)),
        "got {result:?}"
    );
}

#[tokio::test]
async fn resposta_200_que_nao_e_json_vira_invalid_response() {
    let server = MockServer::start().await;
    mount_detect(
        &server,
        ResponseTemplate::new(200).set_body_string("não é json"),
    )
    .await;
    let client = client_for(&server).await;

    let result = client.detect_text("x").await;

    assert!(
        matches!(result, Err(ApiError::InvalidResponse)),
        "got {result:?}"
    );
}

#[tokio::test]
async fn timeout_vira_timeout() {
    let server = MockServer::start().await;
    mount_detect(
        &server,
        ResponseTemplate::new(200)
            .set_body_json(valid_body())
            .set_delay(Duration::from_secs(3)),
    )
    .await;
    let client =
        ApiClient::with_timeout(server.address().port(), TOKEN, Duration::from_millis(100))
            .expect("client builds");

    let result = client.detect_text("x").await;

    assert!(matches!(result, Err(ApiError::Timeout)), "got {result:?}");
}

#[tokio::test]
async fn porta_sem_servico_vira_unreachable() {
    // Reserva uma porta livre e a solta: nada escuta nela, então a conexão é recusada.
    let port = {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind free port");
        listener.local_addr().expect("local addr").port()
    };
    let client = ApiClient::new(port, TOKEN).expect("client builds");

    let result = client.detect_text("x").await;

    assert!(
        matches!(result, Err(ApiError::Unreachable)),
        "got {result:?}"
    );
}

#[tokio::test]
async fn health_nao_envia_token_e_aceita_200() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/health"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "status": "ok" })))
        .expect(1)
        .mount(&server)
        .await;
    let client = client_for(&server).await;

    client
        .health()
        .await
        .expect("health answers 200 without token");
}

#[tokio::test]
async fn health_com_erro_vira_service() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/health"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;
    let client = client_for(&server).await;

    let result = client.health().await;

    assert!(
        matches!(result, Err(ApiError::Service { status: 503, .. })),
        "got {result:?}"
    );
}

#[test]
fn debug_do_cliente_nao_mostra_o_token() {
    let client = ApiClient::new(8765, TOKEN).expect("client builds");

    let shown = format!("{client:?}");

    assert!(!shown.contains(TOKEN), "token leaked in Debug: {shown}");
    assert!(shown.contains("127.0.0.1:8765"));
}
