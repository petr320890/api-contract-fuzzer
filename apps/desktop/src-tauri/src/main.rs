.invoke_handler(tauri::generate_handler![
  api::openapi::load_openapi_from_file,
  api::contract::build_method_contract,
  api::cases::generate_negative_cases,
  api::runner::run_cases
])