use serde_json::Value;
use std::fs;

#[tauri::command]
pub fn load_openapi_from_file(path: String) -> Result<Value, String> {
    let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;

    let spec: Value = if path.ends_with(".yaml") || path.ends_with(".yml") {
        let v: serde_yaml::Value = serde_yaml::from_str(&content).map_err(|e| e.to_string())?;
        serde_json::to_value(v).map_err(|e| e.to_string())?
    } else {
        serde_json::from_str(&content).map_err(|e| e.to_string())?
    };

    Ok(spec)
}