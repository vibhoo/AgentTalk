#[test]
fn provider_formats_are_isolated() {
    assert!(provider("other").is_err());
    let history = vec!["Hi".into(), "Hello".into(), "Next".into()];
    assert_eq!(body("claude", &history)["messages"][1]["role"], "assistant");
    assert_eq!(body("gemini", &history)["contents"][1]["role"], "model");
    assert_eq!(
        answer("claude", &json!({"content":[{"text":"Yes"}]})),
        "Yes"
    );
    assert_eq!(
        answer(
            "gemini",
            &json!({"candidates":[{"content":{"parts":[{"thought":true,"text":"skip"},{"text":"OK"}]}}]})
        ),
        "OK"
    );
}

use serde_json::{json, Value};
use std::{collections::HashMap, sync::Mutex, time::Duration};

pub type Keys = Mutex<HashMap<String, String>>;
const CLAUDE: &str = "claude-haiku-4-5-20251001";
const GEMINI: &str = "gemini-3.5-flash-lite";

fn provider(agent: &str) -> Result<(&'static str, &'static str), String> {
    match agent {
        "claude" => Ok(("https://api.anthropic.com/v1", CLAUDE)),
        "gemini" => Ok(("https://generativelanguage.googleapis.com/v1beta", GEMINI)),
        _ => Err("Unknown agent".into()),
    }
}

fn body(agent: &str, history: &[String]) -> Value {
    let messages: Vec<_> = history
        .iter()
        .enumerate()
        .map(|(i, text)| {
            let user = i % 2 == 0;
            if agent == "claude" {
                json!({"role":if user{"user"}else{"assistant"},"content":text})
            } else {
                json!({"role":if user{"user"}else{"model"},"parts":[{"text":text}]})
            }
        })
        .collect();
    if agent == "claude" {
        json!({"model":CLAUDE,"max_tokens":4096,"messages":messages})
    } else {
        json!({"contents":messages})
    }
}

fn answer(agent: &str, data: &Value) -> String {
    let parts = if agent == "claude" {
        &data["content"]
    } else {
        &data["candidates"][0]["content"]["parts"]
    };
    parts
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| p["thought"] != true)
        .filter_map(|p| p["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

async fn request(agent: &str, key: &str, history: &[String]) -> Result<Value, String> {
    let (base, model) = provider(agent)?;
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(90))
        .build()
        .map_err(|_| "Cannot start HTTPS")?;
    let req = if history.is_empty() {
        client.get(format!("{base}/models/{model}"))
    } else {
        let url = if agent == "claude" {
            format!("{base}/messages")
        } else {
            format!("{base}/models/{model}:generateContent")
        };
        client.post(url).json(&body(agent, history))
    };
    let req = if agent == "claude" {
        req.header("anthropic-version", "2023-06-01")
            .header("x-api-key", key)
    } else {
        req.header("x-goog-api-key", key)
    };
    let response = req
        .send()
        .await
        .map_err(|_| "Could not reach provider. Check your connection.")?;
    match response.status().as_u16() {
        200 => response
            .json()
            .await
            .map_err(|_| "Invalid provider response".into()),
        400 | 401 | 403 => Err("Check your API key, model access and billing.".into()),
        429 => Err("Provider quota or rate limit reached.".into()),
        code => Err(format!("Provider returned HTTP {code}.")),
    }
}

#[tauri::command]
pub async fn connect(
    agent: String,
    key: String,
    keys: tauri::State<'_, Keys>,
) -> Result<(), String> {
    let key = key.trim();
    if key.is_empty() || key.len() > 1024 || !key.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("Enter a valid API key.".into());
    }
    request(&agent, key, &[]).await?;
    keys.lock().unwrap().insert(agent, key.into());
    Ok(())
}

#[tauri::command]
pub async fn cloud_chat(
    window: tauri::WebviewWindow,
    history: Vec<String>,
    keys: tauri::State<'_, Keys>,
) -> Result<String, String> {
    let agent = window.label();
    let key = keys
        .lock()
        .unwrap()
        .get(agent)
        .cloned()
        .ok_or("Connect from the contact list first.")?;
    let data = request(agent, &key, &history).await?;
    let text = answer(agent, &data);
    if text.is_empty() {
        return Err("No text returned. Try another message.".into());
    }
    Ok(text)
}

#[tauri::command]
pub async fn login() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(|| {
        let status = super::codex()
            .arg("login")
            .output()
            .map_err(|_| "Install Codex in ~/.local/bin first.")?;
        if status.status.success() {
            Ok(())
        } else {
            Err("Sign-in failed. Run codex login in Terminal and retry.".to_string())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn key_page(agent: String) -> Result<(), String> {
    let url = match agent.as_str() {
        "claude" => "https://console.anthropic.com/settings/keys",
        "gemini" => "https://aistudio.google.com/apikey",
        _ => return Err("Unknown provider".into()),
    };
    if std::process::Command::new("/usr/bin/open")
        .arg(url)
        .status()
        .is_ok_and(|s| s.success())
    {
        Ok(())
    } else {
        Err("Could not open your browser.".into())
    }
}
