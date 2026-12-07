//! Montagem da aplicação Tauri. É só glue: depende do runtime e de janela,
//! então fica fora da medição de cobertura (ver `ci.yml`) e é testada manualmente.

use tauri::{Manager, RunEvent};

use crate::commands::AppService;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            crate::tray::setup(app)?;
            app.manage(AppService::from_env());
            // Sobe o serviço Python já na abertura. Se falhar, o primeiro comando tenta de novo
            // e a janela mostra o erro.
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let service = handle.state::<AppService>();
                let _ = service.start().await;
            });
            Ok(())
        })
        .on_window_event(crate::tray::handle_window_event)
        .invoke_handler(tauri::generate_handler![crate::commands::analyze_text])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|handle, event| {
        if let RunEvent::Exit = event
            && let Some(service) = handle.try_state::<AppService>()
        {
            // Ao sair, o processo do serviço não pode sobreviver (F1-T05).
            service.stop_blocking();
        }
    });
}
