use serde_json::{json, Value};
use tauri::command;
use uuid::Uuid;

fn uuid() -> String { Uuid::new_v4().to_string() }

fn expected_validation(contract: &Value) -> Vec<i64> {
    contract.get("expectations")
        .and_then(|e| e.get("validationStatusCodes"))
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|x| x.as_i64()).collect())
        .unwrap_or_else(|| vec![400, 422])
}

fn expected_auth(contract: &Value) -> Vec<i64> {
    contract.get("expectations")
        .and_then(|e| e.get("authStatusCodes"))
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|x| x.as_i64()).collect())
        .unwrap_or_else(|| vec![401, 403])
}

fn expected_ct(contract: &Value) -> Vec<i64> {
    contract.get("expectations")
        .and_then(|e| e.get("contentTypeStatusCodes"))
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|x| x.as_i64()).collect())
        .unwrap_or_else(|| vec![415])
}

fn push_case(out: &mut Vec<Value>, name: String, category: &str, mutation: Value, expected: Vec<i64>) {
    out.push(json!({
        "id": uuid(),
        "name": name,
        "category": category,
        "mutation": mutation,
        "expectedStatus": expected
    }));
}

fn wrong_type_value(t: &str) -> Value {
    // "явно неправильные" значения
    match t {
        "string" => json!(123),
        "integer" => json!("abc"),
        "number" => json!("abc"),
        "boolean" => json!("true"),
        "object" => json!("abc"),
        "array" => json!({"x":1}),
        _ => Value::Null
    }
}

fn invalid_format(format: &str) -> Value {
    match format {
        "uuid" => json!("not-a-uuid"),
        "email" => json!("a@"),
        "date-time" => json!("2020-99-99T99:99:99Z"),
        "uri" => json!("ht!tp://bad"),
        _ => json!("invalid")
    }
}

fn enum_invalid(enumv: &Value) -> Option<Value> {
    let arr = enumv.as_array()?;
    // выбираем значение, которого точно нет
    if arr.iter().any(|x| x == &json!("__invalid__")) {
        Some(json!("__invalid_2__"))
    } else {
        Some(json!("__invalid__"))
    }
}

fn walk_body_fields(schema: &Value, prefix: Vec<String>, out: &mut Vec<(Vec<String>, Value)>) {
    // out: (path, field)
    if let Some(props) = schema.get("properties").and_then(|p| p.as_array()) {
        for f in props {
            let name = f.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let mut p2 = prefix.clone();
            p2.push(name.clone());
            out.push((p2.clone(), f.clone()));

            // recursion for object/array
            if f.get("type").and_then(|x| x.as_str()) == Some("object") {
                walk_body_fields(f, p2, out);
            }
            if f.get("type").and_then(|x| x.as_str()) == Some("array") {
                if let Some(items) = f.get("items") {
                    // for arrays, point to items too (optional later)
                    if items.get("type").and_then(|x| x.as_str()) == Some("object") {
                        walk_body_fields(items, p2, out);
                    }
                }
            }
        }
    }
}

#[command]
pub async fn generate_negative_cases(contract: Value) -> Result<Value, String> {
    let mut cases: Vec<Value> = vec![];

    let exp_val = expected_validation(&contract);
    let exp_auth = expected_auth(&contract);
    let exp_ct = expected_ct(&contract);

    // headers/query/path: required + type + enum + format + constraints(min/max len)
    for (loc_key, loc_name) in [("headers","header"), ("query","query"), ("pathParams","path")] {
        if let Some(arr) = contract.get(loc_key).and_then(|x| x.as_array()) {
            for f in arr {
                let name = f.get("name").and_then(|x| x.as_str()).unwrap_or("");
                let required = f.get("required").and_then(|x| x.as_bool()).unwrap_or(false);
                let ftype = f.get("type").and_then(|x| x.as_str()).unwrap_or("string");

                // required removal
                if required {
                    push_case(&mut cases,
                        format!("{loc_name}.{name} missing"),
                        "required",
                        json!({"kind":"remove","target":{"location":loc_name,"path":[name]}}),
                        exp_val.clone()
                    );
                }

                // type mismatch
                push_case(&mut cases,
                    format!("{loc_name}.{name} wrong type"),
                    "type",
                    json!({"kind":"set","target":{"location":loc_name,"path":[name]},"value": wrong_type_value(ftype)}),
                    exp_val.clone()
                );

                // format
                if let Some(fmt) = f.get("constraints").and_then(|c| c.get("format")).and_then(|x| x.as_str()) {
                    push_case(&mut cases,
                        format!("{loc_name}.{name} invalid format ({fmt})"),
                        "format",
                        json!({"kind":"set","target":{"location":loc_name,"path":[name]},"value": invalid_format(fmt)}),
                        exp_val.clone()
                    );
                }

                // enum invalid
                if let Some(e) = f.get("constraints").and_then(|c| c.get("enum")) {
                    if let Some(v) = enum_invalid(e) {
                        push_case(&mut cases,
                            format!("{loc_name}.{name} invalid enum"),
                            "enum",
                            json!({"kind":"set","target":{"location":loc_name,"path":[name]},"value": v}),
                            exp_val.clone()
                        );
                    }
                }

                // constraints for strings: minLength/maxLength
                if ftype == "string" {
                    if let Some(minl) = f.get("constraints").and_then(|c| c.get("minLength")).and_then(|x| x.as_i64()) {
                        if minl > 0 {
                            push_case(&mut cases,
                                format!("{loc_name}.{name} too short"),
                                "constraints",
                                json!({"kind":"set","target":{"location":loc_name,"path":[name]},"value": ""}),
                                exp_val.clone()
                            );
                        }
                    }
                    if let Some(maxl) = f.get("constraints").and_then(|c| c.get("maxLength")).and_then(|x| x.as_i64()) {
                        if maxl > 0 && maxl < 2000 {
                            let long = "x".repeat((maxl as usize) + 1);
                            push_case(&mut cases,
                                format!("{loc_name}.{name} too long"),
                                "constraints",
                                json!({"kind":"set","target":{"location":loc_name,"path":[name]},"value": long}),
                                exp_val.clone()
                            );
                        }
                    }
                }
            }
        }
    }

    // body fields
    if let Some(body) = contract.get("body") {
        if let Some(schema) = body.get("schema") {
            let mut fields: Vec<(Vec<String>, Value)> = vec![];
            walk_body_fields(schema, vec![], &mut fields);

            for (path, f) in fields {
                let required = f.get("required").and_then(|x| x.as_bool()).unwrap_or(false);
                let ftype = f.get("type").and_then(|x| x.as_str()).unwrap_or("string");

                let path_str = path.join(".");

                if required {
                    push_case(&mut cases,
                        format!("body.{path_str} missing"),
                        "required",
                        json!({"kind":"remove","target":{"location":"body","path": path}}),
                        exp_val.clone()
                    );
                }

                push_case(&mut cases,
                    format!("body.{path_str} wrong type"),
                    "type",
                    json!({"kind":"set","target":{"location":"body","path": path},"value": wrong_type_value(ftype)}),
                    exp_val.clone()
                );

                if let Some(fmt) = f.get("constraints").and_then(|c| c.get("format")).and_then(|x| x.as_str()) {
                    push_case(&mut cases,
                        format!("body.{path_str} invalid format ({fmt})"),
                        "format",
                        json!({"kind":"set","target":{"location":"body","path": path},"value": invalid_format(fmt)}),
                        exp_val.clone()
                    );
                }

                if let Some(e) = f.get("constraints").and_then(|c| c.get("enum")) {
                    if let Some(v) = enum_invalid(e) {
                        push_case(&mut cases,
                            format!("body.{path_str} invalid enum"),
                            "enum",
                            json!({"kind":"set","target":{"location":"body","path": path},"value": v}),
                            exp_val.clone()
                        );
                    }
                }
            }
        }
    }

    // protocol cases
    push_case(&mut cases,
        "content-type invalid".to_string(),
        "contentType",
        json!({"kind":"setContentType","value":"text/plain"}),
        exp_ct
    );

    // auth drop (если юзер сам настроит auth через seed headers, но этот кейс всё равно полезен)
    push_case(&mut cases,
        "authorization missing".to_string(),
        "auth",
        json!({"kind":"dropAuth"}),
        exp_auth
    );

    Ok(json!(cases))
}