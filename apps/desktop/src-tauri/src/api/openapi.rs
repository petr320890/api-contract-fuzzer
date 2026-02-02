use serde_json::Value;
use std::fs;
use tauri::command;

#[command]
pub async fn load_openapi_from_file(path: String) -> Result<Value, String> {
    let content = fs::read_to_string(path)
        .map_err(|e| e.to_string())?;

    let spec: Value = if path.ends_with(".yaml") || path.ends_with(".yml") {
        serde_yaml::from_str(&content).map_err(|e| e.to_string())?
    } else {
        serde_json::from_str(&content).map_err(|e| e.to_string())?
    };

    Ok(spec)
}