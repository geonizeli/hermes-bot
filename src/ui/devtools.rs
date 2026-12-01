//! Maintainer tools (offscreen renders). Build with `--features devtools`.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui_kit::assets::Assets;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, Entity, HeadlessAppContext, WindowBounds, WindowOptions,
    platform::{current_headless_renderer, current_platform},
    px, size,
};
use serde_json::{Value, json};

use super::root::RootView;
use super::state::{AppEvent, AppState, Bot};
use crate::backend::store::{Config, Server, UiPrefs};
use crate::backend::theme::ThemeChoice;

fn screenshot(cx: &mut HeadlessAppContext, handle: gpui_kit::AnyWindowHandle, path: &Path) {
    // Lay out once, then let entrances (conversation rise_in, etc.) finish
    // before the capture — otherwise the chat paints at opacity 0.
    cx.update_window(handle, |_, window, cx| window.render_frame(cx)).unwrap();
    cx.advance_clock(Duration::from_millis(500));
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.render_to_image()
    })
    .unwrap()
    .expect("offscreen renderer required")
    .save(path)
    .unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
}

fn ask(state: &Entity<AppState>, cx: &mut HeadlessAppContext, method: &str, params: Value) {
    state.update(cx, |_, cx| {
        cx.emit(AppEvent::ServerRequest {
            id: json!(1),
            method: method.into(),
            params,
        });
    });
    cx.run_until_parked();
}

fn now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

fn demo_config() -> Config {
    Config {
        servers: vec![Server {
            id: "s1".into(),
            name: "Hermes".into(),
            url: "https://hermes.example".into(),
            provider: String::new(),
            username: String::new(),
        }],
        active_server: Some("s1".into()),
        ui: UiPrefs { side_panel_open: false, ..Default::default() },
        ..Default::default()
    }
}

fn demo_bots() -> Vec<Bot> {
    vec![
        Bot {
            name: "default".into(),
            display_name: "Hermes".into(),
            description: "A helpful coding agent on your Hermes server.".into(),
            model: "grok-4".into(),
            is_default: true,
            preview: "Say hello to start your chat.".into(),
            ..Default::default()
        },
        Bot {
            name: "research".into(),
            display_name: "Research".into(),
            description: "Looks things up and writes notes.".into(),
            model: "grok-4".into(),
            preview: "Found three sources on GPUI.".into(),
            ..Default::default()
        },
    ]
}

struct Shot {
    cx: HeadlessAppContext,
    handle: gpui_kit::AnyWindowHandle,
    root: Entity<RootView>,
    state: Entity<AppState>,
    _dir: tempfile::TempDir,
}

fn open_demo() -> Shot {
    let mut cx = HeadlessAppContext::with_platform(
        current_platform(true).text_system(),
        Arc::new(Assets),
        current_headless_renderer,
    );
    cx.update(|cx| {
        gpui_kit::init(cx);
        super::theme::init(cx);
    });

    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("servers.json");
    let config = demo_config();

    let (handle, root) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: Default::default(),
                        size: size(px(1280.), px(820.)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |window, cx| {
                    let state = cx.new(|cx| {
                        let mut s = AppState::with_config(config, config_path, cx);
                        s.connected = true;
                        s.active_bot = "default".into();
                        s.bots = demo_bots();
                        s.session_info = json!({
                            "model": "grok-4",
                            "provider": "xai",
                            "reasoning_effort": "high",
                        });
                        s
                    });
                    cx.new(|cx| RootView::with_state(state, window, cx))
                },
            )
        })
        .unwrap();

    cx.update_window(handle, |_, window, cx| window.render_frame(cx)).unwrap();
    let state = root.read_with(&cx, |r, _| r.state.clone());
    Shot { cx, handle, root, state, _dir: dir }
}

fn conversation_rows() -> Vec<Value> {
    let t = now();
    vec![
        json!({
            "role": "user",
            "text": "How do I package Hermes Bot for Arch and Windows?",
            "timestamp": t - 90.0,
            "rowId": 1,
        }),
        json!({
            "role": "tool",
            "name": "read_file",
            "summary": "Read README.md",
            "args": "{\"path\": \"README.md\"}",
            "result": "Develop section with bin/build-for-* scripts.",
            "duration": 0.08,
            "timestamp": t - 80.0,
            "rowId": 2,
        }),
        json!({
            "role": "assistant",
            "text": "Use the packaging scripts in `bin/`:\n\n1. **Arch** — `bin/build-for-archlinux`, then `bin/install-for-archlinux`\n2. **Windows** — `bin\\build-for-windows.ps1` (MSVC toolchain)\n\nThere's also `bin/build-for-appimage` for a portable Linux build, and `bin/build-for-macos` for a `.app` bundle.",
            "reasoning": "The README lists platform-specific build-for-* and install-for-* scripts for each OS.",
            "timestamp": t - 20.0,
            "rowId": 3,
        }),
    ]
}

/// Writes PNG walkthrough images for inline approval/clarify (and a modal sudo contrast).
pub fn capture_prompt_screenshots(out: &Path) {
    std::fs::create_dir_all(out).expect("artifacts dir");
    let mut shot = open_demo();

    ask(
        &shot.state,
        &mut shot.cx,
        "approval",
        json!({
            "command": "rm -rf build/",
            "description": "Remove the local build output so the next compile starts clean."
        }),
    );
    screenshot(&mut shot.cx, shot.handle, &out.join("inline_approval_prompt.png"));
    assert!(shot.root.read_with(&shot.cx, |r, cx| r.request.read(cx).inline));

    ask(
        &shot.state,
        &mut shot.cx,
        "clarify",
        json!({
            "questions": [
                { "qid": "env", "question": "Which environment?", "choices": ["staging", "production"] },
                { "qid": "detail", "question": "Anything else to note?" }
            ]
        }),
    );
    screenshot(&mut shot.cx, shot.handle, &out.join("inline_clarify_questionnaire.png"));

    ask(
        &shot.state,
        &mut shot.cx,
        "sudo",
        json!({ "prompt": "Password for sudo", "command": "apt install ripgrep" }),
    );
    screenshot(&mut shot.cx, shot.handle, &out.join("modal_sudo_prompt.png"));
    assert!(!shot.root.read_with(&shot.cx, |r, cx| r.request.read(cx).inline));
}

/// Offscreen PNGs of the scheduled-jobs panel: pause and run, then a paused
/// job with the notice a server shows when it can't run one yet.
pub fn capture_jobs_screenshots(out: &Path) {
    std::fs::create_dir_all(out).expect("artifacts dir");
    let next = (chrono::Utc::now() + chrono::Duration::hours(2)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let last = (chrono::Utc::now() - chrono::Duration::hours(14)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let jobs = vec![
        json!({
            "id": "daily",
            "title": "Daily brief",
            "schedule": "0 9 * * 1-5",
            "prompt": "Summarize overnight mail and today's calendar.",
            "nextRunAt": next,
            "lastRunAt": last,
            "lastStatus": "ok",
            "deliver": "chat",
            "paused": false,
        }),
        json!({
            "id": "weekly",
            "title": "Weekly review",
            "schedule": "0 17 * * 5",
            "prompt": "Write the week's notes.",
            "nextRunAt": "",
            "lastRunAt": last,
            "lastStatus": "ok",
            "deliver": "chat",
            "paused": true,
        }),
    ];

    let mut shot = open_demo();
    shot.state.update(&mut shot.cx, |s, cx| {
        s.set_theme(ThemeChoice::Dark, cx);
        s.load_transcript(conversation_rows());
        s.jobs = jobs;
        s.config.ui.side_panel_open = true;
        s.config.ui.side_panel_tab = "jobs".into();
        cx.notify();
    });
    expand_job(&mut shot, "daily");
    screenshot(&mut shot.cx, shot.handle, &out.join("jobs_pause_and_run.png"));

    shot.state.update(&mut shot.cx, |s, cx| {
        s.jobs_notice = crate::backend::cron::RUN_UNSUPPORTED.into();
        cx.notify();
    });
    expand_job(&mut shot, "weekly");
    screenshot(&mut shot.cx, shot.handle, &out.join("jobs_paused_resume.png"));
}

fn expand_job(shot: &mut Shot, id: &str) {
    let id = id.to_string();
    shot.root.update(&mut shot.cx, |root, cx| {
        root.chat.update(cx, |chat, cx| {
            chat.jobs_expanded.update(cx, |set, cx| {
                set.clear();
                set.insert(id);
                cx.notify();
            });
        });
    });
    shot.cx.run_until_parked();
}

/// Offscreen PNGs for the README: empty chat, a conversation (dark + light).
pub fn capture_readme_screenshots(out: &Path) {
    std::fs::create_dir_all(out).expect("screenshots dir");

    // Empty greeting with bots in the sidebar.
    {
        let mut shot = open_demo();
        shot.state.update(&mut shot.cx, |s, cx| s.set_theme(ThemeChoice::Dark, cx));
        shot.cx.run_until_parked();
        screenshot(&mut shot.cx, shot.handle, &out.join("chat_empty.png"));
    }

    // A short conversation on the dark theme.
    {
        let mut shot = open_demo();
        shot.state.update(&mut shot.cx, |s, cx| {
            s.set_theme(ThemeChoice::Dark, cx);
            s.load_transcript(conversation_rows());
            // Open the reasoning block so the shot shows that UI.
            if let Some(ix) = s.rows.iter().position(|r| !r.reasoning.is_empty()) {
                s.toggle_reasoning(ix);
            }
            cx.notify();
        });
        shot.cx.run_until_parked();
        screenshot(&mut shot.cx, shot.handle, &out.join("chat_conversation.png"));
    }

    // Same conversation on the light theme.
    {
        let mut shot = open_demo();
        shot.state.update(&mut shot.cx, |s, cx| {
            s.set_theme(ThemeChoice::Light, cx);
            s.load_transcript(conversation_rows());
            cx.notify();
        });
        shot.cx.run_until_parked();
        screenshot(&mut shot.cx, shot.handle, &out.join("chat_light.png"));
    }
}
