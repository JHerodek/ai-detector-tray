pub mod api;
mod app;
mod autostart;
mod result_format;
pub mod service;
mod tray;

pub use app::run;

/// Comando de exemplo do template; substituído em F1.
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg(test)]
mod tests {
    use super::greet;

    #[test]
    fn greet_inclui_o_nome() {
        assert!(greet("Ana").contains("Ana"));
    }
}
