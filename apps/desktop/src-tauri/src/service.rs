//! Ciclo de vida do serviço Python local (F1-T05).
//!
//! Ao iniciar, o app escolhe uma porta livre em `127.0.0.1`, gera um token de sessão
//! em memória, inicia o serviço com `AIDT_PORT` e `AIDT_TOKEN` e espera
//! `GET /v1/health`. Ao sair, encerra o processo.
//!
//! Regras:
//! - Token e porta vão só para o ambiente do processo filho, nunca para a linha de
//!   comando, arquivo ou log. Nenhuma mensagem de erro inclui caminho ou segredo.
//! - Dev: `uv run python -m app` em `backend/` (caminho em `AIDT_BACKEND_DIR`).
//! - Produção: o executável sidecar entra como nova variante de [`LaunchSpec`] em
//!   F4-T01; o restante do ciclo de vida não muda.
//!
//! A lógica (porta, token, espera, reinício) depende só de [`ServiceRunner`], para
//! ser testada com processo falso. [`ProcessRunner`] é a parte que fala com o SO.

use std::fmt;
use std::future::Future;
use std::net::{Ipv4Addr, SocketAddrV4, TcpListener};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use thiserror::Error;

use crate::api::ApiClient;

/// Tempo máximo para o serviço responder `GET /v1/health` depois de iniciado.
pub const HEALTH_TIMEOUT: Duration = Duration::from_secs(30);
/// Intervalo entre duas tentativas de `GET /v1/health`.
pub const HEALTH_POLL_INTERVAL: Duration = Duration::from_millis(250);
/// Tempo limite de cada tentativa isolada de `GET /v1/health`.
const HEALTH_ATTEMPT_TIMEOUT: Duration = Duration::from_secs(2);
/// Bytes aleatórios do token da sessão (256 bits).
const TOKEN_BYTES: usize = 32;

/// Variável com o diretório do backend em dev.
pub const BACKEND_DIR_VAR: &str = "AIDT_BACKEND_DIR";
/// Em builds de debug, sem `AIDT_BACKEND_DIR`, usa o `backend/` do repositório.
const DEV_BACKEND_FALLBACK: Option<&str> = if cfg!(debug_assertions) {
    Some(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../backend"))
} else {
    None
};

const ENV_PORT: &str = "AIDT_PORT";
const ENV_TOKEN: &str = "AIDT_TOKEN";
const DEV_PROGRAM: &str = "uv";
const DEV_ARGS: [&str; 4] = ["run", "python", "-m", "app"];
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Falhas do ciclo de vida. Mensagens fixas: sem caminho, porta, token ou saída do processo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ServiceError {
    /// Não foi possível reservar uma porta livre em `127.0.0.1`.
    #[error("could not find a free local port")]
    NoFreePort,
    /// Falha ao obter bytes aleatórios do sistema para o token.
    #[error("could not generate the session token")]
    TokenGeneration,
    /// Local do serviço não configurado (ex.: `AIDT_BACKEND_DIR` ausente fora de debug).
    #[error("the local service location is not configured")]
    NotConfigured,
    /// O processo do serviço não pôde ser iniciado.
    #[error("could not start the local service")]
    Spawn,
    /// O processo saiu antes de responder `/v1/health`.
    #[error("the local service stopped before answering")]
    ExitedEarly,
    /// `/v1/health` não respondeu dentro de `HEALTH_TIMEOUT`.
    #[error("the local service did not answer within 30 seconds")]
    HealthTimeout,
}

/// Estado do serviço visto pelo app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceState {
    /// Sem serviço ativo: nunca iniciou, foi parado ou caiu. A UI mostra "Serviço parado".
    Stopped,
    /// Processo vivo e `/v1/health` respondeu.
    Running,
}

/// Porta e token de uma execução do serviço. Existe só em memória.
#[derive(Clone)]
pub struct Session {
    pub port: u16,
    pub token: String,
}

// Debug manual para o token nunca aparecer em log.
impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session")
            .field("port", &self.port)
            .field("token", &"<redacted>")
            .finish()
    }
}

/// Como o serviço é iniciado. Hoje só existe o modo de desenvolvimento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchSpec {
    /// Dev: `uv run python -m app` dentro de `backend_dir`.
    DevBackend { backend_dir: PathBuf },
    // Produção (F4-T01): `Sidecar { executable: PathBuf }`, sem mudar o restante.
}

/// Monta a configuração de dev a partir do valor de `AIDT_BACKEND_DIR` e do padrão de debug.
///
/// # Errors
/// Retorna `ServiceError::NotConfigured` se nenhum dos dois valores existir.
pub fn resolve_dev_launch(
    override_dir: Option<&str>,
    fallback: Option<&str>,
) -> Result<LaunchSpec, ServiceError> {
    let dir = override_dir
        .filter(|value| !value.trim().is_empty())
        .or(fallback)
        .ok_or(ServiceError::NotConfigured)?;
    Ok(LaunchSpec::DevBackend {
        backend_dir: PathBuf::from(dir),
    })
}

/// Lê `AIDT_BACKEND_DIR` do ambiente e aplica o padrão de debug.
///
/// # Errors
/// Retorna `ServiceError::NotConfigured` se a variável não existir e o padrão não valer.
pub fn dev_launch_from_env() -> Result<LaunchSpec, ServiceError> {
    let from_env = std::env::var(BACKEND_DIR_VAR).ok();
    resolve_dev_launch(from_env.as_deref(), DEV_BACKEND_FALLBACK)
}

/// Reserva uma porta livre em `127.0.0.1` e a devolve. Há uma janela pequena entre
/// soltar a porta e o serviço abri-la; se outro processo pegar a porta, a espera falha.
///
/// # Errors
/// Retorna `ServiceError::NoFreePort` se o SO não der uma porta.
pub fn pick_free_port() -> Result<u16, ServiceError> {
    let listener = TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0))
        .map_err(|_| ServiceError::NoFreePort)?;
    let port = listener
        .local_addr()
        .map_err(|_| ServiceError::NoFreePort)?
        .port();
    drop(listener);
    Ok(port)
}

/// Gera um token de sessão com 32 bytes aleatórios, em hexadecimal (64 caracteres).
///
/// # Errors
/// Retorna `ServiceError::TokenGeneration` se o SO não fornecer bytes aleatórios.
pub fn generate_token() -> Result<String, ServiceError> {
    let mut bytes = [0_u8; TOKEN_BYTES];
    getrandom::fill(&mut bytes).map_err(|_| ServiceError::TokenGeneration)?;
    Ok(encode_hex(&bytes))
}

/// Codifica bytes em hexadecimal minúsculo.
#[must_use]
pub fn encode_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Monta o comando do serviço. Porta e token vão no ambiente; a linha de comando não tem segredo.
pub fn build_command(launch: &LaunchSpec, session: &Session) -> Command {
    let mut command = match launch {
        LaunchSpec::DevBackend { backend_dir } => {
            let mut command = Command::new(DEV_PROGRAM);
            command.args(DEV_ARGS).current_dir(backend_dir);
            command
        }
    };
    command
        .env(ENV_PORT, session.port.to_string())
        .env(ENV_TOKEN, &session.token)
        // Saída do serviço descartada: logs do backend não podem ir para o app.
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    hide_console(&mut command);
    command
}

#[cfg(windows)]
fn hide_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console(_command: &mut Command) {}

/// Processo do serviço já iniciado.
pub trait ServiceChild: Send {
    /// `true` enquanto o processo estiver rodando. Não bloqueia.
    fn is_alive(&mut self) -> bool;
    /// Encerra o processo e o que ele iniciou. Pode ser chamado mais de uma vez.
    fn terminate(&mut self);
}

/// Como iniciar o serviço e como perguntar se ele está saudável. Trocável em testes.
pub trait ServiceRunner: Send + Sync {
    type Child: ServiceChild;

    /// Inicia o processo com a sessão dada.
    ///
    /// # Errors
    /// Retorna `ServiceError::Spawn` se o processo não puder ser criado.
    fn spawn(&self, launch: &LaunchSpec, session: &Session) -> Result<Self::Child, ServiceError>;

    /// Uma tentativa de `GET /v1/health`. `true` se respondeu com sucesso.
    fn is_healthy(&self, session: &Session) -> impl Future<Output = bool> + Send;
}

/// Runner real: inicia processos do SO e consulta o serviço por HTTP em `127.0.0.1`.
#[derive(Debug, Default, Clone, Copy)]
pub struct ProcessRunner;

/// Processo real. No Windows, `terminate` mata a árvore: `uv run` deixa o Python como filho,
/// e sem isso o Python sobreviveria e seguraria a porta.
#[derive(Debug)]
pub struct ProcessChild {
    child: Child,
}

impl ServiceChild for ProcessChild {
    fn is_alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    fn terminate(&mut self) {
        #[cfg(windows)]
        {
            let pid = self.child.id().to_string();
            let mut taskkill = Command::new("taskkill");
            taskkill
                .args(["/PID", pid.as_str(), "/T", "/F"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            hide_console(&mut taskkill);
            let _ = taskkill.status();
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl ServiceRunner for ProcessRunner {
    type Child = ProcessChild;

    fn spawn(&self, launch: &LaunchSpec, session: &Session) -> Result<ProcessChild, ServiceError> {
        build_command(launch, session)
            .spawn()
            .map(|child| ProcessChild { child })
            .map_err(|_| ServiceError::Spawn)
    }

    fn is_healthy(&self, session: &Session) -> impl Future<Output = bool> + Send {
        let port = session.port;
        let token = session.token.clone();
        async move {
            match ApiClient::with_timeout(port, token, HEALTH_ATTEMPT_TIMEOUT) {
                Ok(client) => client.health().await.is_ok(),
                Err(_) => false,
            }
        }
    }
}

/// Serviço local: inicia, espera a saúde, detecta queda, reinicia e para.
///
/// Depois de `restart`, a sessão muda (porta e token novos): clientes já criados
/// com a sessão antiga precisam ser recriados a partir de `session()`.
pub struct LocalService<R: ServiceRunner> {
    runner: R,
    launch: Result<LaunchSpec, ServiceError>,
    health_timeout: Duration,
    poll_interval: Duration,
    running: Option<Running<R::Child>>,
}

struct Running<C> {
    session: Session,
    child: C,
}

impl<R: ServiceRunner> LocalService<R> {
    /// Serviço com os tempos de produção (`HEALTH_TIMEOUT`, `HEALTH_POLL_INTERVAL`).
    /// `launch` é `Err` quando a configuração falhou; `start` devolve esse erro.
    pub fn new(runner: R, launch: Result<LaunchSpec, ServiceError>) -> Self {
        Self::with_timing(runner, launch, HEALTH_TIMEOUT, HEALTH_POLL_INTERVAL)
    }

    /// Como `new`, com tempos próprios (útil em testes).
    pub fn with_timing(
        runner: R,
        launch: Result<LaunchSpec, ServiceError>,
        health_timeout: Duration,
        poll_interval: Duration,
    ) -> Self {
        Self {
            runner,
            launch,
            health_timeout,
            poll_interval,
            running: None,
        }
    }

    /// Estado atual. Não confere se o processo caiu; para isso use `check`.
    pub fn state(&self) -> ServiceState {
        if self.running.is_some() {
            ServiceState::Running
        } else {
            ServiceState::Stopped
        }
    }

    /// Sessão ativa, se houver.
    pub fn session(&self) -> Option<&Session> {
        self.running.as_ref().map(|running| &running.session)
    }

    /// Confere se o processo ainda vive. Se caiu, limpa o processo (e o que ele deixou
    /// para trás) e devolve `Stopped`.
    pub fn check(&mut self) -> ServiceState {
        if let Some(running) = self.running.as_mut()
            && running.child.is_alive()
        {
            return ServiceState::Running;
        }
        self.stop();
        ServiceState::Stopped
    }

    /// Inicia o serviço e espera `/v1/health`. Se já estiver rodando, não faz nada.
    ///
    /// # Errors
    /// Ver `ServiceError`. Em caso de erro, nenhum processo fica rodando.
    pub async fn start(&mut self) -> Result<(), ServiceError> {
        if self.check() == ServiceState::Running {
            return Ok(());
        }
        let launch = self.launch.clone()?;
        let session = Session {
            port: pick_free_port()?,
            token: generate_token()?,
        };
        let mut child = self.runner.spawn(&launch, &session)?;
        match self.wait_until_healthy(&session, &mut child).await {
            Ok(()) => {
                self.running = Some(Running { session, child });
                Ok(())
            }
            Err(error) => {
                child.terminate();
                Err(error)
            }
        }
    }

    /// Para o serviço, se estiver rodando. Chamado ao sair do app.
    pub fn stop(&mut self) {
        if let Some(mut running) = self.running.take() {
            running.child.terminate();
        }
    }

    /// Para e inicia de novo, com sessão nova.
    ///
    /// # Errors
    /// Ver `start`.
    pub async fn restart(&mut self) -> Result<(), ServiceError> {
        self.stop();
        self.start().await
    }

    async fn wait_until_healthy(
        &self,
        session: &Session,
        child: &mut R::Child,
    ) -> Result<(), ServiceError> {
        let runner = &self.runner;
        let poll_interval = self.poll_interval;
        let waiting = async {
            loop {
                if runner.is_healthy(session).await {
                    return Ok(());
                }
                if !child.is_alive() {
                    return Err(ServiceError::ExitedEarly);
                }
                tokio::time::sleep(poll_interval).await;
            }
        };
        match tokio::time::timeout(self.health_timeout, waiting).await {
            Ok(result) => result,
            Err(_) => Err(ServiceError::HealthTimeout),
        }
    }
}

impl<R: ServiceRunner> Drop for LocalService<R> {
    fn drop(&mut self) {
        self.stop();
    }
}
