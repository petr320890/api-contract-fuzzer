use serde_json::{json, Value};
use std::time::Instant;

use futures::{stream::FuturesUnordered, StreamExt};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};

fn set_in_object(mut obj: Value, path: &[String], value: Value) -> Value {
    if path.is_empty() {
        return obj;
    }

    let mut cur = &mut obj;

    for (i, key) in path.iter().enumerate() {
        let is_last = i == path.len() - 1;

        if is_last {
            if let Some(map) = cur.as_object_mut() {
                map.insert(key.clone(), value);
            }
            break;
        } else {
            // descend or create object
            if cur.get(key).is_none() {
                if let Some(map) = cur.as_object_mut() {
                    map.insert(key.clone(), json!({}));
                }
            }
            cur = cur.get_mut(key).unwrap();
        }
    }

    obj
}

fn remove_in_object(mut obj: Value, path: &[String]) -> Value {
    if path.is_empty() {
        return obj;
    }
    let mut cur = &mut obj;
    for (i, key) in path.iter().enumerate() {
        let is_last = i == path.len() - 1;
        if is_last {
            if let Some(map) = cur.as_object_mut() {
                map.remove(key);
            }
        } else {
            if cur.get(key).is_none() {
                return obj;
            }
            cur = cur.get_mut(key).unwrap();
        }
    }
    obj
}

fn build_curl(method: &str, url: &str, headers: &[(String, String)], body: Option<&str>) -> String {
    let mut parts: Vec<String> = vec![
        "curl".to_string(),
        "-i".to_string(),
        "-X".to_string(),
        method.to_string(),
        format!("'{}'", url),
    ];
    for (k, v) in headers {
        parts.push("-H".to_string());
        parts.push(format!("'{}: {}'", k, v.replace('\'', "\\'")));
    }
    if let Some(b) = body {
        parts.push("--data-raw".to_string());
        parts.push(format!("'{}'", b.replace('\'', "\\'")));
    }
    parts.join(" ")
}

#[tauri::command]
pub async fn run_cases(run_req: Value) -> Result<Value, String> {
    let base_url = run_req
        .get("baseUrl")
        .and_then(|x| x.as_str())
        .ok_or("baseUrl missing")?
        .to_string();

    let contract = run_req
        .get("contract")
        .cloned()
        .ok_or("contract missing")?;

    let cases = run_req
        .get("cases")
        .and_then(|x| x.as_array())
        .ok_or("cases missing")?
        .clone();

    let concurrency = run_req
        .get("concurrency")
        .and_then(|x| x.as_u64())
        .unwrap_or(8) as usize;

    let timeout_ms = run_req
        .get("timeoutMs")
        .and_then(|x| x.as_u64())
        .unwrap_or(8000);

    let method = contract
        .get("method")
        .and_then(|x| x.as_str())
        .unwrap_or("GET")
        .to_string();

    let path = contract
        .get("path")
        .and_then(|x| x.as_str())
        .unwrap_or("/")
        .to_string();

    let seed = contract
        .get("seed")
        .cloned()
        .unwrap_or(json!({"headers":{},"query":{},"body":null}));

    let seed_headers = seed.get("headers").cloned().unwrap_or(json!({}));
    let seed_query = seed.get("query").cloned().unwrap_or(json!({}));
    let seed_body = seed.get("body").cloned().unwrap_or(Value::Null);

    // ВАЖНО: вычисляем contentType заранее, чтобы не захватывать `contract` в spawn_one.
    let default_content_type = contract
        .get("body")
        .and_then(|b| b.get("contentType"))
        .and_then(|x| x.as_str())
        .unwrap_or("application/json")
        .to_string();

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_millis(timeout_ms))
        .build()
        .map_err(|e| e.to_string())?;

    let run_id = uuid::Uuid::new_v4().to_string();

    let mut futs = FuturesUnordered::new();
    let mut results: Vec<Value> = vec![];

    let mut idx = 0usize;

    // NOTE: spawn_one НЕ захватывает `contract`, чтобы closure можно было вызывать много раз.
    let spawn_one = |case: Value,
                     client: reqwest::Client,
                     base_url: String,
                     method: String,
                     path: String,
                     seed_headers: Value,
                     seed_query: Value,
                     seed_body: Value,
                     default_content_type: String| async move {
        let case_id = case
            .get("id")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();

        let expected = case.get("expectedStatus").cloned().unwrap_or(json!([400, 422]));
        let mutation = case.get("mutation").cloned().unwrap_or(json!({}));

        // apply mutation to request data
        let mut headers_val = seed_headers;
        let mut query_val = seed_query;
        let mut body_val = seed_body;

        let mut content_type = default_content_type;

        let kind = mutation.get("kind").and_then(|x| x.as_str()).unwrap_or("");

        if kind == "setContentType" {
            content_type = mutation
                .get("value")
                .and_then(|x| x.as_str())
                .unwrap_or("text/plain")
                .to_string();
        } else if kind == "dropAuth" {
            if let Some(map) = headers_val.as_object_mut() {
                map.remove("Authorization");
                map.remove("authorization");
            }
        } else {
            let target = mutation.get("target").cloned().unwrap_or(json!({}));
            let loc = target
                .get("location")
                .and_then(|x| x.as_str())
                .unwrap_or("");

            let p = target
                .get("path")
                .and_then(|x| x.as_array())
                .cloned()
                .unwrap_or_default();

            let path_vec: Vec<String> = p
                .iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect();

            if kind == "remove" {
                match loc {
                    "header" => {
                        headers_val = remove_in_object(headers_val, &path_vec);
                    }
                    "query" => {
                        query_val = remove_in_object(query_val, &path_vec);
                    }
                    "body" => {
                        body_val = remove_in_object(body_val, &path_vec);
                    }
                    _ => {}
                }
            } else if kind == "set" {
                let v = mutation.get("value").cloned().unwrap_or(Value::Null);
                match loc {
                    "header" => {
                        headers_val = set_in_object(headers_val, &path_vec, v);
                    }
                    "query" => {
                        query_val = set_in_object(query_val, &path_vec, v);
                    }
                    "body" => {
                        body_val = set_in_object(body_val, &path_vec, v);
                    }
                    _ => {}
                }
            }
        }

        // build URL (MVP)
        let mut url = format!("{}{}", base_url.trim_end_matches('/'), path);
        url = url.replace('{', "").replace('}', "");

        let mut req = client
            .request(method.parse().unwrap(), &url);

        // query
        if let Some(qmap) = query_val.as_object() {
            let mut qp: Vec<(String, String)> = vec![];
            for (k, v) in qmap {
                qp.push((
                    k.clone(),
                    v.as_str()
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| v.to_string()),
                ));
            }
            req = req.query(&qp);
        }

        // headers
        let mut header_pairs: Vec<(String, String)> = vec![];
        let mut hm = HeaderMap::new();

        if let Some(hmap) = headers_val.as_object() {
            for (k, v) in hmap {
                let val_str = v
                    .as_str()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| v.to_string());

                header_pairs.push((k.clone(), val_str.clone()));

                if let (Ok(hn), Ok(hv)) = (
                    HeaderName::from_bytes(k.as_bytes()),
                    HeaderValue::from_str(&val_str),
                ) {
                    hm.insert(hn, hv);
                }
            }
        }

        hm.insert(
            reqwest::header::CONTENT_TYPE,
            HeaderValue::from_str(&content_type)
                .unwrap_or(HeaderValue::from_static("application/json")),
        );
        req = req.headers(hm);

        // body
        let mut body_text: Option<String> = None;
        if !body_val.is_null() && method != "GET" && method != "HEAD" {
            let bt = body_val.to_string();
            body_text = Some(bt.clone());
            req = req.body(bt);
        }

        // curl
        let curl = build_curl(&method, &url, &header_pairs, body_text.as_deref());

        // run
        let t0 = Instant::now();
        let mut status: Option<i64> = None;
        let mut resp_body: Option<String> = None;
        let mut resp_headers: Option<Value> = None;
        let mut err: Option<String> = None;

        match req.send().await {
            Ok(resp) => {
                status = Some(resp.status().as_u16() as i64);

                let mut h = serde_json::Map::new();
                for (k, v) in resp.headers().iter() {
                    h.insert(k.to_string(), json!(v.to_str().unwrap_or("").to_string()));
                }
                resp_headers = Some(Value::Object(h));

                let text = resp.text().await.unwrap_or_else(|_| "".to_string());
                let trimmed = if text.len() > 20000 {
                    text[..20000].to_string()
                } else {
                    text
                };
                resp_body = Some(trimmed);
            }
            Err(e) => {
                err = Some(e.to_string());
            }
        }

        let dur = t0.elapsed().as_millis() as i64;

        // verdict logic
        let expected_arr = expected
            .as_array()
            .cloned()
            .unwrap_or_else(|| vec![json!(400), json!(422)]);

        let expected_set: std::collections::HashSet<i64> =
            expected_arr.iter().filter_map(|x| x.as_i64()).collect();

        let mut ok = false;
        let mut suspicious = false;

        if let Some(sc) = status {
            ok = expected_set.contains(&sc);

            let cat = case.get("category").and_then(|x| x.as_str()).unwrap_or("");

            if cat == "required"
                || cat == "type"
                || cat == "format"
                || cat == "enum"
                || cat == "constraints"
            {
                if sc >= 200 && sc < 300 {
                    suspicious = true;
                }
                if sc >= 500 {
                    suspicious = true;
                }
            }

            if cat == "auth" {
                if sc >= 200 && sc < 300 {
                    suspicious = true;
                }
            }
        } else {
            suspicious = true;
        }

        json!({
            "caseId": case_id,
            "status": status,
            "ok": ok,
            "suspicious": suspicious,
            "durationMs": dur,
            "error": err,
            "responseBody": resp_body,
            "responseHeaders": resp_headers,
            "curl": curl
        })
    };

    while idx < cases.len() || !futs.is_empty() {
        while idx < cases.len() && futs.len() < concurrency {
            let c = cases[idx].clone();

            futs.push(spawn_one(
                c,
                client.clone(),
                base_url.clone(),
                method.clone(),
                path.clone(),
                seed_headers.clone(),
                seed_query.clone(),
                seed_body.clone(),
                default_content_type.clone(),
            ));

            idx += 1;
        }

        if let Some(r) = futs.next().await {
            results.push(r);
        }
    }

    Ok(json!({
        "runId": run_id,
        "results": results
    }))
}