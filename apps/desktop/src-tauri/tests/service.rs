//! Testes do ciclo de vida do serviço local, com processo e saúde falsos (sem processo real,
//! sem rede). A única conexão real é o bind em `127.0.0.1:0` para escolher porta.

use std::future::Future;
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use desktop_lib::service::{
    LaunchSpec, LocalService, ServiceChild, ServiceError, ServiceRunner, ServiceState, Session,
    build_command, encode_hex, generate_token, pick_free_port, resolve_dev_launch,
};

/// Estado compartilhado entre o runner falso, os processos falsos e o teste.
#[derive(Default)]
struct Shared {
    spawns: AtomicUsize,
    probes: AtomicUsize,
    /// Número da tentativa de health que responde OK. `0` significa nunca.
    healthy_at_probe: AtomicUsize,
    alive: AtomicBool,
    exit_on_spawn: AtomicBool,
    fail_spawn: AtomicBool,
    terminations: AtomicUsize,
    sessions: Mutex<Vec<(u16, String)>>,
}

#[derive(Clone)]
struct FakeRunner(Arc<Shared>);

struct FakeChild(Arc<Shared>);

impl ServiceChild for FakeChild {
    fn is_alive(&mut self) -> bool {
        self.0.alive.load(Ordering::SeqCst)
    }

    fn terminate(&mut self) {
        self.0.alive.store(false, Ordering::SeqCst);
        self.0.terminations.fetch_add(1, Ordering::SeqCst);
    }
}

impl ServiceRunner for FakeRunner {
    type Child = FakeChild;

    fn spawn(&self, _launch: &LaunchSpec, session: &Session) -> Result<FakeChild, ServiceError> {
        if self.0.fail_spawn.load(Ordering::SeqCst) {
            return Err(ServiceError::Spawn);
        }
        self.0.spawns.fetch_add(1, Ordering::SeqCst);
        self.0
            .sessions
            .lock()
            .expect("sessions lock")
            .push((session.port, session.token.clone()));
        let exits = self.0.exit_on_spawn.load(Ordering::SeqCst);
        self.0.alive.store(!exits, Ordering::SeqCst);
        Ok(FakeChild(Arc::clone(&self.0)))
    }

    fn is_healthy(&self, _session: &Session) -> impl Future<Output = bool> + Send {
        let attempt = self.0.probes.fetch_add(1, Ordering::SeqCst) + 1;
        let healthy = match self.0.healthy_at_probe.load(Ordering::SeqCst) {
            0 => false,
            at => attempt >= at,
        };
        async move { healthy }
    }
}

fn dev_launch() -> Result<LaunchSpec, ServiceError> {
    Ok(LaunchSpec::DevBackend {
        backend_dir: PathBuf::from("backend"),
    })
}

/// Serviço com processo falso. `healthy_at` = tentativa que responde OK (0 = nunca).
fn setup(healthy_at: usize, timeout_ms: u64) -> (Arc<Shared>, LocalService<FakeRunner>) {
    let shared = Arc::new(Shared::default());
    shared.healthy_at_probe.store(healthy_at, Ordering::SeqCst);
    let service = LocalService::with_timing(
        FakeRunner(Arc::clone(&shared)),
        dev_launch(),
        Duration::from_millis(timeout_ms),
        Duration::from_millis(5),
    );
    (shared, service)
}

fn session_for_test(port: u16, token: &str) -> Session {
    Session {
        port,
        token: token.to_owned(),
    }
}

#[test]
fn pick_free_port_devolve_porta_de_loopback_reutilizavel() {
    let port = pick_free_port().expect("port");
    assert_ne!(port, 0);
    // A porta foi solta: dá para ligar nela de novo em 127.0.0.1.
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("port is free");
    assert_eq!(listener.local_addr().expect("addr").port(), port);
}

#[test]
fn generate_token_tem_64_caracteres_hex_minusculos() {
    let token = generate_token().expect("token");
    assert_eq!(token.len(), 64);
    assert!(
        token
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    );
}

#[test]
fn generate_token_nao_repete() {
    let first = generate_token().expect("token");
    let second = generate_token().expect("token");
    assert_ne!(first, second);
}

#[test]
fn encode_hex_usa_minusculas_e_dois_digitos_por_byte() {
    assert_eq!(encode_hex(&[0x00, 0xff, 0x10, 0xab]), "00ff10ab");
    assert_eq!(encode_hex(&[]), "");
}

#[test]
fn resolve_dev_launch_prefere_a_variavel() {
    let launch = resolve_dev_launch(Some("C:/backend"), Some("fallback")).expect("launch");
    assert_eq!(
        launch,
        LaunchSpec::DevBackend {
            backend_dir: PathBuf::from("C:/backend")
        }
    );
}

#[test]
fn resolve_dev_launch_usa_padrao_quando_variavel_ausente_ou_vazia() {
    let from_fallback = resolve_dev_launch(None, Some("fallback")).expect("launch");
    let from_blank = resolve_dev_launch(Some("   "), Some("fallback")).expect("launch");
    let expected = LaunchSpec::DevBackend {
        backend_dir: PathBuf::from("fallback"),
    };
    assert_eq!(from_fallback, expected);
    assert_eq!(from_blank, expected);
}

#[test]
fn resolve_dev_launch_sem_nada_e_nao_configurado() {
    assert_eq!(
        resolve_dev_launch(None, None),
        Err(ServiceError::NotConfigured)
    );
}

#[test]
fn build_command_manda_segredo_so_no_ambiente() {
    let session = session_for_test(4321, "tok-secreto");
    let launch = LaunchSpec::DevBackend {
        backend_dir: PathBuf::from("/bk"),
    };
    let command = build_command(&launch, &session);

    assert_eq!(command.get_program().to_string_lossy(), "uv");
    let args: Vec<String> = command
        .get_args()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert_eq!(args, ["run", "python", "-m", "app"]);
    assert_eq!(
        command.get_current_dir().map(|p| p.to_path_buf()),
        Some(PathBuf::from("/bk"))
    );

    let envs: Vec<(String, Option<String>)> = command
        .get_envs()
        .map(|(k, v)| {
            (
                k.to_string_lossy().into_owned(),
                v.map(|v| v.to_string_lossy().into_owned()),
            )
        })
        .collect();
    assert!(envs.contains(&("AIDT_PORT".to_owned(), Some("4321".to_owned()))));
    assert!(envs.contains(&("AIDT_TOKEN".to_owned(), Some("tok-secreto".to_owned()))));
    assert!(!args.iter().any(|a| a.contains("tok-secreto")));
}

#[test]
fn session_debug_redige_o_token() {
    let session = session_for_test(1, "tok-secreto");
    let shown = format!("{session:?}");
    assert!(!shown.contains("tok-secreto"));
    assert!(shown.contains("redacted"));
}

#[test]
fn mensagens_de_erro_nao_trazem_caminho_nem_segredo() {
    let errors = [
        ServiceError::NoFreePort,
        ServiceError::TokenGeneration,
        ServiceError::NotConfigured,
        ServiceError::Spawn,
        ServiceError::ExitedEarly,
        ServiceError::HealthTimeout,
    ];
    for error in errors {
        let text = error.to_string();
        assert!(!text.contains('/') && !text.contains('\\'), "{text}");
        assert!(!text.contains("AIDT"), "{text}");
    }
}

#[tokio::test]
async fn start_fica_rodando_quando_health_responde() {
    let (shared, mut service) = setup(3, 2_000);
    assert_eq!(service.state(), ServiceState::Stopped);

    service.start().await.expect("start");

    assert_eq!(service.state(), ServiceState::Running);
    assert_eq!(shared.spawns.load(Ordering::SeqCst), 1);
    assert!(shared.probes.load(Ordering::SeqCst) >= 3);
    let session = service.session().expect("session");
    let (port, token) = shared.sessions.lock().expect("lock")[0].clone();
    assert_eq!(session.port, port);
    assert_eq!(session.token, token);
    assert_eq!(token.len(), 64);
}

#[tokio::test]
async fn start_e_idempotente_enquanto_roda() {
    let (shared, mut service) = setup(1, 2_000);
    service.start().await.expect("first start");
    service.start().await.expect("second start");
    assert_eq!(shared.spawns.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn start_expira_sem_health_e_encerra_o_processo() {
    let (shared, mut service) = setup(0, 60);

    let result = service.start().await;

    assert_eq!(result, Err(ServiceError::HealthTimeout));
    assert_eq!(service.state(), ServiceState::Stopped);
    assert!(service.session().is_none());
    assert!(shared.terminations.load(Ordering::SeqCst) >= 1);
}

#[tokio::test]
async fn start_falha_rapido_se_o_processo_sai_antes_do_health() {
    let (shared, mut service) = setup(0, 5_000);
    shared.exit_on_spawn.store(true, Ordering::SeqCst);

    let began = Instant::now();
    let result = service.start().await;

    assert_eq!(result, Err(ServiceError::ExitedEarly));
    assert!(began.elapsed() < Duration::from_secs(2));
    assert_eq!(service.state(), ServiceState::Stopped);
}

#[tokio::test]
async fn falha_de_spawn_vira_erro_sem_processo() {
    let (shared, mut service) = setup(1, 2_000);
    shared.fail_spawn.store(true, Ordering::SeqCst);

    assert_eq!(service.start().await, Err(ServiceError::Spawn));
    assert_eq!(shared.spawns.load(Ordering::SeqCst), 0);
    assert_eq!(service.state(), ServiceState::Stopped);
}

#[tokio::test]
async fn configuracao_ausente_impede_o_start() {
    let shared = Arc::new(Shared::default());
    shared.healthy_at_probe.store(1, Ordering::SeqCst);
    let mut service = LocalService::with_timing(
        FakeRunner(Arc::clone(&shared)),
        Err(ServiceError::NotConfigured),
        Duration::from_millis(2_000),
        Duration::from_millis(5),
    );

    assert_eq!(service.start().await, Err(ServiceError::NotConfigured));
    assert_eq!(shared.spawns.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn queda_vira_parado_e_reiniciar_troca_a_sessao() {
    let (shared, mut service) = setup(1, 2_000);
    service.start().await.expect("start");
    let first_token = service.session().expect("session").token.clone();

    // O processo cai.
    shared.alive.store(false, Ordering::SeqCst);
    assert_eq!(service.check(), ServiceState::Stopped);
    assert_eq!(service.state(), ServiceState::Stopped);
    assert!(service.session().is_none());

    service.restart().await.expect("restart");

    assert_eq!(service.state(), ServiceState::Running);
    assert_eq!(shared.spawns.load(Ordering::SeqCst), 2);
    let second_token = service.session().expect("session").token.clone();
    assert_ne!(first_token, second_token);
}

#[tokio::test]
async fn check_com_processo_vivo_continua_rodando() {
    let (_shared, mut service) = setup(1, 2_000);
    service.start().await.expect("start");
    assert_eq!(service.check(), ServiceState::Running);
}

#[test]
fn check_sem_processo_devolve_parado() {
    let (_shared, mut service) = setup(1, 2_000);
    assert_eq!(service.check(), ServiceState::Stopped);
}

#[tokio::test]
async fn stop_encerra_o_processo() {
    let (shared, mut service) = setup(1, 2_000);
    service.start().await.expect("start");

    service.stop();

    assert_eq!(service.state(), ServiceState::Stopped);
    assert_eq!(shared.terminations.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn sair_do_servico_encerra_o_processo() {
    let (shared, mut service) = setup(1, 2_000);
    service.start().await.expect("start");

    drop(service);

    assert_eq!(shared.terminations.load(Ordering::SeqCst), 1);
}
