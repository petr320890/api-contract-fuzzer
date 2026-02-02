use serde_json::{json, Value};
use tauri::command;
use uuid::Uuid;

// helper: safely get string
fn s(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(|x| x.as_str()).map(|x| x.to_string())
}

fn boolv(v: &Value, key: &str) -> bool {
    v.get(key).and_then(|x| x.as_bool()).unwrap_or(false)
}

fn mk_id(prefix: &str, name: &str, loc: &str) -> String {
    format!("{}:{}:{}:{}", prefix, loc, name, Uuid::new_v4())
}

/// Convert a JSON Schema-like object from OpenAPI into our ContractField (simplified).
/// MVP: handles type, description, enum, min/max, minLength/maxLength, pattern, format, items, properties, required.
fn schema_to_field(name: &str, location: &str, required: bool, schema: &Value) -> Value {
    let mut field_type = schema.get("type").and_then(|t| t.as_str()).unwrap_or("object").to_string();

    // nullable handling (OpenAPI 3.0)
    // if nullable=true and type is not "null", we still keep original type (null will be a negative mutation later)
    // OpenAPI 3.1 uses JSON Schema with type: ["string","null"] - MVP ignores arrays for now
    if schema.get("type").map(|t| t.is_array()).unwrap_or(false) {
        // pick first non-null type if array
        if let Some(arr) = schema.get("type").and_then(|t| t.as_array()) {
            for item in arr {
                if item.as_str().unwrap_or("") != "null" {
                    field_type = item.as_str().unwrap_or("object").to_string();
                    break;
                }
            }
        }
    }

    let mut constraints = json!({});

    for k in [
        "minLength","maxLength","pattern","format",
        "minimum","maximum","exclusiveMinimum","exclusiveMaximum","multipleOf",
        "minItems","maxItems","uniqueItems","additionalProperties"
    ] {
        if let Some(val) = schema.get(k) {
            constraints[k] = val.clone();
        }
    }

    if let Some(e) = schema.get("enum") {
        constraints["enum"] = e.clone();
    }

    // properties
    let mut props: Vec<Value> = vec![];
    if field_type == "object" {
        if let Some(properties) = schema.get("properties").and_then(|p| p.as_object()) {
            let required_list: Vec<String> = schema.get("required")
                .and_then(|r| r.as_array())
                .map(|arr| arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
                .unwrap_or_default();

            for (prop_name, prop_schema) in properties {
                let is_req = required_list.iter().any(|x| x == prop_name);
                props.push(schema_to_field(prop_name, location, is_req, prop_schema));
            }
        }
    }

    // items
    let mut items: Option<Value> = None;
    if field_type == "array" {
        if let Some(item_schema) = schema.get("items") {
            items = Some(schema_to_field("items", location, true, item_schema));
        }
    }

    let desc = schema.get("description").and_then(|d| d.as_str()).map(|x| x.to_string());

    json!({
        "id": mk_id("fld", name, location),
        "name": name,
        "location": location,
        "required": required,
        "type": field_type,
        "description": desc,
        "constraints": constraints,
        "properties": props,
        "items": items
    })
}

/// Extract params list (path/query/header) from operation + pathItem.
/// MVP: parameters can be in both; operation overrides duplicates by (name,in)
fn collect_parameters(path_item: &Value, op: &Value) -> Vec<Value> {
    let mut params: Vec<Value> = vec![];

    let mut push_params = |arr: &Value| {
        if let Some(list) = arr.as_array() {
            for p in list {
                params.push(p.clone());
            }
        }
    };

    if let Some(p) = path_item.get("parameters") { push_params(p); }
    if let Some(p) = op.get("parameters") { push_params(p); }

    // de-duplicate by name+in (keep last)
    let mut map = std::collections::HashMap::<String, Value>::new();
    for p in params {
        let name = p.get("name").and_then(|x| x.as_str()).unwrap_or("");
        let inn = p.get("in").and_then(|x| x.as_str()).unwrap_or("");
        map.insert(format!("{}:{}", inn, name), p);
    }
    map.into_values().collect()
}

#[command]
pub async fn build_method_contract(spec: Value, path: String, method: String) -> Result<Value, String> {
    let paths = spec.get("paths").and_then(|p| p.as_object())
        .ok_or("Spec has no paths")?;

    let path_item = paths.get(&path).ok_or("Path not found")?;
    let op = path_item.get(&method.to_lowercase()).ok_or("Method not found on path")?;

    let op_id = s(op, "operationId").unwrap_or_else(|| format!("{}_{}", method.to_uppercase(), path));
    let title = format!("{} {}", method.to_uppercase(), path);

    // servers: OpenAPI 3 has top-level servers and operation-level servers
    let mut servers: Vec<String> = vec![];
    if let Some(arr) = spec.get("servers").and_then(|x| x.as_array()) {
        for it in arr {
            if let Some(url) = it.get("url").and_then(|u| u.as_str()) {
                servers.push(url.to_string());
            }
        }
    }
    if let Some(arr) = op.get("servers").and_then(|x| x.as_array()) {
        servers.clear();
        for it in arr {
            if let Some(url) = it.get("url").and_then(|u| u.as_str()) {
                servers.push(url.to_string());
            }
        }
    }

    // parameters
    let params = collect_parameters(path_item, op);

    let mut headers: Vec<Value> = vec![];
    let mut query: Vec<Value> = vec![];
    let mut path_params: Vec<Value> = vec![];

    for p in params {
        let name = p.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let inn  = p.get("in").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let required = p.get("required").and_then(|x| x.as_bool()).unwrap_or(false);

        // schema for parameter: p.schema (OAS3) or p.type (swagger2) — MVP supports OAS3 primarily
        let schema = p.get("schema").cloned().unwrap_or_else(|| json!({"type":"string"}));
        let f = schema_to_field(&name, &inn, required, &schema);

        match inn.as_str() {
            "header" => headers.push(f),
            "query"  => query.push(f),
            "path"   => path_params.push(f),
            _ => {}
        }
    }

    // request body (OAS3)
    let mut body: Option<Value> = None;
    if let Some(rb) = op.get("requestBody") {
        if let Some(content) = rb.get("content").and_then(|c| c.as_object()) {
            // prefer application/json
            let mut content_type = "application/json".to_string();
            if !content.contains_key("application/json") {
                if let Some((k,_)) = content.iter().next() {
                    content_type = k.to_string();
                }
            }

            if let Some(mt) = content.get(&content_type) {
                if let Some(schema) = mt.get("schema") {
                    let root = schema_to_field("body", "body", true, schema);
                    body = Some(json!({
                        "contentType": content_type,
                        "schema": root
                    }));
                }
            }
        }
    }

    // seed defaults (MVP minimal)
    let seed = json!({
        "headers": {},
        "query": {},
        "body": null
    });

    let expectations = json!({
        "validationStatusCodes": [400, 422],
        "authStatusCodes": [401, 403],
        "contentTypeStatusCodes": [415]
    });

    Ok(json!({
        "id": op_id,
        "title": title,
        "method": method.to_uppercase(),
        "path": path,
        "servers": servers,
        "headers": headers,
        "query": query,
        "pathParams": path_params,
        "body": body,
        "seed": seed,
        "expectations": expectations
    }))
}