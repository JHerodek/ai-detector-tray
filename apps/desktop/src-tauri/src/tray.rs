//! Ícone de bandeja: menu "Abrir"/"Sair", tooltip e janela principal que só se esconde.
//!
//! Depende do runtime do Tauri, então não tem teste unitário de janela. A formatação
//! do texto do tooltip fica em `result_format.rs`. Teste manual descrito no PR da F1-T03.

use tauri::menu::{Menu, MenuEvent, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Manager, Window, WindowEvent};

/// Rótulo da janela principal, definido em `tauri.conf.json` (padrão `main`).
pub const MAIN_WINDOW_LABEL: &str = "main";

/// Tooltip exibido antes de qualquer análise.
pub const INITIAL_TOOLTIP: &str = "Nenhuma análise ainda";

const TRAY_ID: &str = "main-tray";
const MENU_OPEN: &str = "open";
const MENU_QUIT: &str = "quit";

/// Cria o ícone de bandeja. Chamado uma vez no `setup` do Tauri.
pub fn setup(app: &App) -> tauri::Result<()> {
    let handle = app.handle().clone();

    let open = MenuItem::with_id(&handle, MENU_OPEN, "Abrir", true, None::<&str>)?;
    let quit = MenuItem::with_id(&handle, MENU_QUIT, "Sair", true, None::<&str>)?;
    let menu = Menu::with_items(&handle, &[&open, &quit])?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(INITIAL_TOOLTIP)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(handle_menu_event)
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

fn handle_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        MENU_OPEN => show_main_window(app),
        MENU_QUIT => app.exit(0),
        _ => {}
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
