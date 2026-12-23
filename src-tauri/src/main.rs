mod cloud;
#[test]
fn parses_codex_reply() {
    assert_eq!(
        reply(r#"{"type":"item.completed","item":{"type":"agent_message","text":"Hello"}}"#)
            .as_deref(),
        Some("Hello")
    );
    assert_eq!(reply(r#"{"type":"item.started"}"#), None);
}
use serde_json::Value;
use std::{
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Command, Stdio},
    sync::Mutex,
};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_notification::NotificationExt;

fn codex() -> Command {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let mut cmd = Command::new(home.join(".local/bin/codex"));
    cmd.env(
        "PATH",
        format!(
            "{}/.local/bin:/opt/homebrew/bin:/usr/local/bin:{}",
            home.display(),
            std::env::var("PATH").unwrap_or_default()
        ),
    );
    cmd
}
#[tauri::command]
async fn connected() -> bool {
    codex()
        .args(["login", "status"])
        .output()
        .is_ok_and(|o| o.status.success())
}
type Projects = Mutex<std::collections::HashMap<String, PathBuf>>;

fn teammate(label: &str) -> Result<&'static str, String> {
    match label {
        "alex" => Ok("Alex"),
        "maya" => Ok("Maya"),
        "sam" => Ok("Sam"),
        _ => Err("Unknown teammate".into()),
    }
}

fn project_for(projects: &Projects, label: &str) -> Result<PathBuf, String> {
    projects
        .lock()
        .unwrap()
        .get(label)
        .cloned()
        .ok_or_else(|| "Choose a folder first".into())
}

#[tauri::command]
async fn folder(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    dir: tauri::State<'_, Projects>,
) -> Result<Option<String>, String> {
    teammate(window.label())?;
    let Some(file) = app.dialog().file().blocking_pick_folder() else {
        return Ok(None);
    };
    let path = file
        .into_path()
        .map_err(|e| e.to_string())?
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let label = path.display().to_string();
    dir.lock().unwrap().insert(window.label().into(), path);
    Ok(Some(label))
}

fn reply(line: &str) -> Option<String> {
    let e: Value = serde_json::from_str(line).ok()?;
    if e["type"] == "item.completed" && e["item"]["type"] == "agent_message" {
        return Some(e["item"]["text"].as_str()?.to_owned());
    }
    None
}

fn run(
    path: PathBuf,
    prompt: String,
    task: bool,
    session: Option<String>,
    events: tauri::ipc::Channel<String>,
) -> Result<(String, String), String> {
    let mut cmd = codex();
    cmd.current_dir(path).args([
        "-a",
        "never",
        "exec",
        "--sandbox",
        if task { "workspace-write" } else { "read-only" },
        "--skip-git-repo-check",
        "--json",
    ]);
    if let Some(id) = &session {
        if id.len() != 36 || !id.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
            return Err("Invalid conversation".into());
        }
        cmd.args(["resume", id]);
    }
    let mut child = cmd
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let sent = child.stdin.take().unwrap().write_all(prompt.as_bytes());
    let mut thread = session;
    let mut answer = None;
    let mut failed = false;
    let mut error = "Codex stopped without a reply. Check your login and connection.".to_string();
    for line in BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map_while(Result::ok)
    {
        if let Some(text) = reply(&line) {
            answer = Some(text.clone());
            let _ = events.send(text);
            continue;
        }
        if let Ok(e) = serde_json::from_str::<Value>(&line) {
            match e["type"].as_str() {
                Some("thread.started") => thread = e["thread_id"].as_str().map(String::from),
                Some("turn.failed") => {
                    failed = true;
                    if let Some(message) = e["error"]["message"].as_str() {
                        error = message.to_string()
                    }
                }
                _ => (),
            }
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    if sent.is_err() || !status.success() || failed {
        return Err(error);
    }
    thread.zip(answer).ok_or(error)
}
#[tauri::command]
async fn send(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    dir: tauri::State<'_, Projects>,
    more: bool,
    prompt: String,
    task: bool,
    session: Option<String>,
    events: tauri::ipc::Channel<String>,
) -> Result<(String, String), String> {
    let name = teammate(window.label())?;
    let path = project_for(&dir, window.label())?;
    let result =
        tauri::async_runtime::spawn_blocking(move || run(path, prompt, task, session, events))
            .await
            .map_err(|e| e.to_string())?;
    if result.is_err() || (!more && (task || !window.is_focused().unwrap_or(false))) {
        let _ = app
            .notification()
            .builder()
            .title(format!("{name} — AgentTalk"))
            .sound("default")
            .body(if result.is_ok() {
                "New reply"
            } else {
                "Needs attention"
            })
            .show();
    }
    result
}
use tauri::{LogicalPosition, LogicalRect, LogicalSize, Manager, WindowEvent};

type Point = LogicalPosition<i32>;
#[derive(Clone, Copy, PartialEq)]
enum Dock {
    Left,
    Right,
    Free,
}

fn dock_position(
    roster: Point,
    width: i32,
    chat: LogicalSize<i32>,
    screen: &LogicalRect<i32, i32>,
    drag: Option<Point>,
    preferred: Dock,
) -> Option<Point> {
    let min = screen.position;
    let max_x = min.x + (screen.size.width - chat.width).max(0);
    let max_y = min.y + (screen.size.height - chat.height).max(0);
    let y = roster.y.clamp(min.y, max_y);
    let left = roster.x - chat.width;
    let right = roster.x + width;
    let sides = if preferred == Dock::Left {
        [left, right]
    } else {
        [right, left]
    };
    for x in sides {
        if (min.x..=max_x).contains(&x)
            && drag.is_none_or(|p| (p.x - x).abs() <= 12 && (p.y - y).abs() <= 12)
        {
            return Some(Point::new(x, y));
        }
    }
    // If neither side fits, keep the chat visible with the least overlap.
    if drag.is_some() {
        return None;
    }
    let x = if min.x - left < right - max_x {
        left
    } else {
        right
    };
    Some(Point::new(x.clamp(min.x, max_x), y))
}

const CHATS: [&str; 5] = ["alex", "maya", "sam", "claude", "gemini"];
type Docks = std::collections::HashMap<&'static str, Mutex<Dock>>;

fn align_chat(app: &tauri::AppHandle, label: &str, dragging: bool) -> tauri::Result<()> {
    let (Some(main), Some(chat)) = (
        app.get_webview_window("main"),
        app.get_webview_window(label),
    ) else {
        return Ok(());
    };
    let Some(monitor) = main.current_monitor()? else {
        return Ok(());
    };
    let docks = app.state::<Docks>();
    let dock = &docks[label];
    let preferred = *dock.lock().unwrap();
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let screen = LogicalRect {
        position: area.position.to_logical(scale),
        size: area.size.to_logical(scale),
    };
    let origin = main.outer_position()?.to_logical(main.scale_factor()?);
    let width = main
        .outer_size()?
        .to_logical::<i32>(main.scale_factor()?)
        .width;
    let size = chat.outer_size()?.to_logical(chat.scale_factor()?);
    let current = chat.outer_position()?.to_logical(chat.scale_factor()?);
    if let Some(target) = dock_position(
        origin,
        width,
        size,
        &screen,
        dragging.then_some(current),
        preferred,
    ) {
        *dock.lock().unwrap() = if target.x < origin.x {
            Dock::Left
        } else {
            Dock::Right
        };
        if target != current {
            chat.set_position(target)?;
        }
    } else {
        *dock.lock().unwrap() = Dock::Free;
    }
    Ok(())
}

#[tauri::command]
fn open_chat(app: tauri::AppHandle, agent: String) -> Result<(), String> {
    if !CHATS.contains(&agent.as_str()) {
        return Err("Unknown agent".into());
    }
    let chat = app
        .get_webview_window(&agent)
        .ok_or("Missing chat window")?;
    chat.unminimize()
        .and_then(|_| align_chat(&app, &agent, false))
        .and_then(|_| chat.show())
        .and_then(|_| chat.set_focus())
        .map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            #[cfg(target_os = "macos")]
            {
                extern "C" {
                    fn installRollup(chat: *mut std::ffi::c_void);
                }
                for label in CHATS {
                    let chat = app
                        .get_webview_window(label)
                        .expect("configured chat window");
                    // Setup runs on the main thread and AppKit retains the event monitor.
                    unsafe { installRollup(chat.ns_window()?) };
                }
            }
            Ok(())
        })
        .manage(cloud::Keys::default())
        .manage(
            CHATS
                .map(|id| (id, Mutex::new(Dock::Right)))
                .into_iter()
                .collect::<Docks>(),
        )
        .manage(Projects::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            connected,
            folder,
            send,
            open_chat,
            cloud::login,
            cloud::key_page,
            cloud::connect,
            cloud::cloud_chat
        ])
        .on_window_event(|window, event| {
            if matches!(event, WindowEvent::Moved(_) | WindowEvent::Resized(_)) {
                for label in CHATS {
                    if window.label() != "main" && window.label() != label {
                        continue;
                    }
                    let dragging =
                        window.label() == label && matches!(event, WindowEvent::Moved(_));
                    let docked = *window.state::<Docks>()[label].lock().unwrap() != Dock::Free;
                    if (dragging || docked)
                        && window
                            .get_webview_window(label)
                            .is_some_and(|w| w.is_visible().unwrap_or(false))
                    {
                        if let Err(error) = align_chat(window.app_handle(), label, dragging) {
                            eprintln!("Cannot dock chat: {error}");
                        }
                    }
                }
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() != "main" {
                    // Keep the conversation and any active task alive when dismissed.
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    for label in CHATS {
                        if let Some(chat) = window.get_webview_window(label) {
                            let _ = chat.destroy();
                        }
                    }
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("AgentTalk failed to start")
}

#[test]
fn docks_beside_contacts_and_keeps_chat_on_screen() {
    let pos = tauri::LogicalPosition::new;
    let screen = tauri::LogicalRect {
        position: pos(-1000, 25),
        size: tauri::LogicalSize::new(1000, 700),
    };
    let chat = tauri::LogicalSize::new(340, 280);
    let place = |x, y, drag| dock_position(pos(x, y), 260, chat, &screen, drag, Dock::Right);
    assert_eq!(place(-900, 90, None), Some(pos(-640, 90)));
    assert_eq!(place(-300, 520, None), Some(pos(-640, 445)));
    assert_eq!(place(-615, 90, Some(pos(-350, 92))), Some(pos(-355, 90)));
    assert_eq!(place(-615, 90, Some(pos(-950, 87))), Some(pos(-955, 90)));
    assert_eq!(place(-615, 90, Some(pos(-310, 90))), None);
}

#[test]
fn project_is_private_to_the_sending_window() {
    let projects = Projects::default();
    projects
        .lock()
        .unwrap()
        .insert("alex".into(), PathBuf::from("/one"));
    assert!(project_for(&projects, "maya").is_err());
    projects
        .lock()
        .unwrap()
        .insert("maya".into(), PathBuf::from("/two"));
    assert_eq!(
        project_for(&projects, "alex").unwrap(),
        PathBuf::from("/one")
    );
    assert_eq!(
        project_for(&projects, "maya").unwrap(),
        PathBuf::from("/two")
    );
    assert!(teammate("claude").is_err());
}
