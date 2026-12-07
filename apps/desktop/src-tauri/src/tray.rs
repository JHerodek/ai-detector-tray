//! Ícone de bandeja: menu "Abrir"/"Sair", tooltip e janela principal que só se esconde.
//!
//! Depende do runtime do Tauri, então não tem teste unitário de janela. A formatação
//! do texto do tooltip fica em `result_format.rs`. Teste manual descrito no PR da F1-T03.

use tauri::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Manager, Window, WindowEvent, Wry};
use tauri_plugin_autostart::{AutoLaunchManager, MacosLauncher, ManagerExt};

use crate::autostart::{
    self, AutostartBackend, AutostartError, apply_startup_default, marker_path, toggle,
};

/// Rótulo da janela principal, definido em `tauri.conf.json` (padrão `main`).
pub const MAIN_WINDOW_LABEL: &str = "main";

/// Tooltip exibido antes de qualquer análise.
pub const INITIAL_TOOLTIP: &str = "Nenhuma análise ainda";

const TRAY_ID: &str = "main-tray";
const MENU_OPEN: &str = "open";
const MENU_AUTOSTART: &str = "autostart";
const MENU_QUIT: &str = "quit";
const AUTOSTART_LABEL: &str = "Iniciar com o Windows";

/// Cria o ícone de bandeja. Chamado uma vez no `setup` do Tauri.
pub fn setup(app: &App) -> tauri::Result<()> {
    let handle = app.handle().clone();

    // Registra o plugin aqui (e não em `app.rs`) para manter o glue num só lugar.
    handle.plugin(tauri_plugin_autostart::init(
        MacosLauncher::LaunchAgent,
        None,
    ))?;
    let autostart_checked = initial_autostart_checked(app);

    let open = MenuItem::with_id(&handle, MENU_OPEN, "Abrir", true, None::<&str>)?;
    let autostart = CheckMenuItem::with_id(
        &handle,
        MENU_AUTOSTART,
        AUTOSTART_LABEL,
        true,
        autostart_checked,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(&handle, MENU_QUIT, "Sair", true, None::<&str>)?;
    let menu = Menu::with_items(&handle, &[&open, &autostart, &quit])?;

    let autostart_item = autostart.clone();
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(INITIAL_TOOLTIP)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| handle_menu_event(app, event, &autostart_item))
        .on_tray_icon_event(handle_tray_event);

    // Usa o ícone padrão gerado pelo scaffold do Tauri (decisão do dono: sem asset novo).
    if let Some(icon) = handle.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(&handle)?;
    Ok(())
}

/// Troca o texto do tooltip da bandeja (ex.: resultado de uma análise).
/// Se a bandeja não existir, não faz nada: o resultado continua na janela.
///
/// # Errors
/// Retorna o erro do Tauri se o tooltip não puder ser alterado.
pub fn set_tooltip(app: &AppHandle, text: &str) -> tauri::Result<()> {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        tray.set_tooltip(Some(text))?;
    }
    Ok(())
}

/// Esconde a janela principal em vez de fechá-la. "Sair" é a única saída do app.
pub fn handle_window_event(window: &Window, event: &WindowEvent) {
    if window.label() != MAIN_WINDOW_LABEL {
        return;
    }
    if let WindowEvent::CloseRequested { api, .. } = event {
        api.prevent_close();
        // Esconder falhar não é fatal: a janela continua aberta e o app segue rodando.
        let _ = window.hide();
    }
}

fn handle_menu_event(app: &AppHandle, event: MenuEvent, autostart: &CheckMenuItem<Wry>) {
    match event.id().as_ref() {
        MENU_OPEN => show_main_window(app),
        MENU_AUTOSTART => toggle_autostart(app, autostart),
        MENU_QUIT => app.exit(0),
        _ => {}
    }
}

/// Inverte o início automático e força o check do item ao estado real, mesmo se o
/// Tauri já tiver alternado o item sozinho antes do evento.
fn toggle_autostart(app: &AppHandle, item: &CheckMenuItem<Wry>) {
    let manager = app.autolaunch();
    let checked = match toggle(&*manager) {
        Ok(enabled) => enabled,
        // Se a escrita falhar, mostra o estado que o sistema de fato tem.
        Err(_) => (*manager).is_enabled().unwrap_or(false),
    };
    // Falha ao atualizar o check não é fatal: o próximo clique reconcilia.
    let _ = item.set_checked(checked);
}

/// Estado inicial do item. Na primeira execução liga o início automático e grava o
/// marcador; depois disso, usa o que o sistema já tem. Erros viram "desligado".
fn initial_autostart_checked(app: &App) -> bool {
    let manager = app.autolaunch();
    let marker = app
        .path()
        .app_config_dir()
        .ok()
        .map(|dir| marker_path(&dir));
    let first_run = marker.as_deref().is_some_and(autostart::is_first_run);

    match apply_startup_default(&*manager, first_run) {
        Ok(enabled) => {
            if let (true, Some(marker)) = (first_run, marker.as_deref()) {
                // Sem o marcador o padrão seria reaplicado na próxima abertura; por isso
                // a falha aqui só é tolerada e não derruba o app.
                let _ = autostart::mark_default_applied(marker);
            }
            enabled
        }
        Err(_) => false,
    }
}

/// Liga o plugin oficial ao trait do módulo `autostart`.
impl AutostartBackend for AutoLaunchManager {
    fn is_enabled(&self) -> Result<bool, AutostartError> {
        AutoLaunchManager::is_enabled(self).map_err(|e| AutostartError::Backend(e.to_string()))
    }

    fn set_enabled(&self, enabled: bool) -> Result<(), AutostartError> {
        let result = if enabled {
            AutoLaunchManager::enable(self)
        } else {
            AutoLaunchManager::disable(self)
        };
        result.map_err(|e| AutostartError::Backend(e.to_string()))
    }
}

fn handle_tray_event(tray: &TrayIcon, event: TrayIconEvent) {
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = event
    {
        show_main_window(tray.app_handle());
    }
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        // Falhas ao mostrar a janela não são fatais; a bandeja continua disponível.
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}
