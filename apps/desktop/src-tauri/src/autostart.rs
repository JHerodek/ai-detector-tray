//! Estado do item "Iniciar com o Windows". Lógica pura, sem janela nem registro.
//!
//! O acesso à configuração de início automático fica atrás de `AutostartBackend`; a
//! implementação sobre `tauri-plugin-autostart` mora em `tray.rs` (glue do Tauri).
//! A primeira execução é detectada por um arquivo marcador no diretório de configuração:
//! na primeira vez o início automático é ligado; depois disso, a escolha do dono é respeitada.

use std::io;
use std::path::{Path, PathBuf};

use thiserror::Error;

/// Nome do arquivo marcador que indica que o padrão inicial já foi aplicado.
pub const MARKER_FILE: &str = "autostart-default-applied";

#[derive(Debug, Error, PartialEq, Eq)]
pub enum AutostartError {
    #[error("falha ao acessar a configuração de início automático: {0}")]
    Backend(String),
}

/// Operações mínimas sobre a configuração de início automático do sistema.
pub trait AutostartBackend {
    fn is_enabled(&self) -> Result<bool, AutostartError>;
    fn set_enabled(&self, enabled: bool) -> Result<(), AutostartError>;
}

/// Caminho do marcador dentro do diretório de configuração do app.
pub fn marker_path(config_dir: &Path) -> PathBuf {
    config_dir.join(MARKER_FILE)
}

/// Primeira execução é quando o marcador ainda não existe.
pub fn is_first_run(marker: &Path) -> bool {
    !marker.exists()
}

/// Grava o marcador, criando o diretório de configuração se preciso.
pub fn mark_default_applied(marker: &Path) -> io::Result<()> {
    if let Some(parent) = marker.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(marker, b"")
}

/// Aplica o padrão inicial (ligado) apenas na primeira execução e devolve o estado atual.
pub fn apply_startup_default<B: AutostartBackend>(
    backend: &B,
    first_run: bool,
) -> Result<bool, AutostartError> {
    if first_run {
        backend.set_enabled(true)?;
    }
    backend.is_enabled()
}

/// Inverte o estado do início automático e devolve o novo estado.
pub fn toggle<B: AutostartBackend>(backend: &B) -> Result<bool, AutostartError> {
    let next = !backend.is_enabled()?;
    backend.set_enabled(next)?;
    Ok(next)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{
        AutostartBackend, AutostartError, apply_startup_default, is_first_run,
        mark_default_applied, marker_path, toggle,
    };

    /// Dublê em memória; `fail` faz todas as operações de escrita falharem.
    struct FakeBackend {
        enabled: Cell<bool>,
        fail: bool,
    }

    impl FakeBackend {
        fn new(enabled: bool) -> Self {
            Self {
                enabled: Cell::new(enabled),
                fail: false,
            }
        }

        fn failing(enabled: bool) -> Self {
            Self {
                enabled: Cell::new(enabled),
                fail: true,
            }
        }
    }

    fn erro() -> AutostartError {
        AutostartError::Backend("simulado".into())
    }

    impl AutostartBackend for FakeBackend {
        fn is_enabled(&self) -> Result<bool, AutostartError> {
            if self.fail {
                return Err(erro());
            }
            Ok(self.enabled.get())
        }

        fn set_enabled(&self, enabled: bool) -> Result<(), AutostartError> {
            if self.fail {
                return Err(erro());
            }
            self.enabled.set(enabled);
            Ok(())
        }
    }

    fn diretorio_temporario(nome: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "aidt-autostart-{nome}-{}-{nanos}",
            std::process::id()
        ))
    }

    #[test]
    fn primeira_execucao_liga_o_item_desligado() {
        let backend = FakeBackend::new(false);
        assert_eq!(apply_startup_default(&backend, true), Ok(true));
        assert!(backend.enabled.get());
    }

    #[test]
    fn primeira_execucao_mantem_ligado_quando_ja_estava() {
        let backend = FakeBackend::new(true);
        assert_eq!(apply_startup_default(&backend, true), Ok(true));
    }

    #[test]
    fn execucoes_seguintes_respeitam_a_escolha_do_dono() {
        let backend = FakeBackend::new(false);
        assert_eq!(apply_startup_default(&backend, false), Ok(false));
        assert!(!backend.enabled.get());
    }

    #[test]
    fn falha_ao_aplicar_o_padrao_propaga_erro() {
        let backend = FakeBackend::failing(false);
        assert_eq!(apply_startup_default(&backend, true), Err(erro()));
    }

    #[test]
    fn falha_ao_ler_o_estado_sem_primeira_execucao_propaga_erro() {
        let backend = FakeBackend::failing(false);
        assert_eq!(apply_startup_default(&backend, false), Err(erro()));
    }

    #[test]
    fn toggle_liga_quando_estava_desligado() {
        let backend = FakeBackend::new(false);
        assert_eq!(toggle(&backend), Ok(true));
        assert!(backend.enabled.get());
    }

    #[test]
    fn toggle_desliga_quando_estava_ligado() {
        let backend = FakeBackend::new(true);
        assert_eq!(toggle(&backend), Ok(false));
        assert!(!backend.enabled.get());
    }

    #[test]
    fn toggle_propaga_erro() {
        let backend = FakeBackend::failing(true);
        assert_eq!(toggle(&backend), Err(erro()));
    }

    #[test]
    fn erro_tem_mensagem_em_portugues() {
        assert_eq!(
            erro().to_string(),
            "falha ao acessar a configuração de início automático: simulado"
        );
    }

    #[test]
    fn caminho_do_marcador_fica_no_diretorio_de_configuracao() {
        let dir = Path::new("config");
        assert_eq!(marker_path(dir), dir.join(super::MARKER_FILE));
    }

    #[test]
    fn marcador_ausente_indica_primeira_execucao_e_presente_nao() {
        let dir = diretorio_temporario("primeira");
        let marker = marker_path(&dir);

        assert!(is_first_run(&marker));
        mark_default_applied(&marker).expect("grava o marcador no diretório temporário");
        assert!(!is_first_run(&marker));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
