//! Montagem da aplicação Tauri. É só glue: depende do runtime e de janela,
//! então fica fora da medição de cobertura (ver `ci.yml`) e é testada manualmente.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![crate::greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
