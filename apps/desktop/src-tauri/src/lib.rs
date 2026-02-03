mod api;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            api::openapi::load_openapi_from_file,
            api::contract::build_method_contract,
            api::cases::generate_negative_cases,
            api::runner::run_cases
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}