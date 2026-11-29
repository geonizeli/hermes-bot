//! Maintainer tools (offscreen renders). Build with `--features devtools`.

use std::path::Path;
use std::sync::Arc;

use gpui_kit::assets::Assets;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, HeadlessAppContext, WindowBounds, WindowOptions,
    platform::{current_headless_renderer, current_platform},
    px, size,
};
use serde_json::json;

use super::root::RootView;
use super::state::{AppEvent, AppState, Bot};
use crate::backend::store::{Config, Server};

fn screenshot(cx: &mut HeadlessAppContext, handle: gpui_kit::AnyWindowHandle, path: &Path) {
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.render_to_image()
    })
    .unwrap()
    .expect("offscreen renderer required")
    .save(path)
    .unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
}

fn ask(state: &gpui_kit::Entity<AppState>, cx: &mut HeadlessAppContext, method: &str, params: serde_json::Value) {
    state.update(cx, |_, cx| {
        cx.emit(AppEvent::ServerRequest {
            id: json!(1),
            method: method.into(),
            params,
        });
    });
    cx.run_until_parked();
}

/// Writes PNG walkthrough images for inline approval/clarify (and a modal sudo contrast).
pub fn capture_prompt_screenshots(out: &Path) {
    std::fs::create_dir_all(out).expect("artifacts dir");

    let mut cx = HeadlessAppContext::with_platform(
        current_platform(true).text_system(),
        Arc::new(Assets),
        current_headless_renderer,
    );
    cx.update(|cx| {
        gpui_kit::init(cx);
        super::theme::init(cx);
    });

    let config = Config {
        servers: vec![Server {
            id: "s1".into(),
            name: "Test server".into(),
            url: "https://hermes.invalid".into(),
            provider: String::new(),
            username: String::new(),
        }],
        active_server: Some("s1".into()),
        ..Default::default()
    };
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("servers.json");

    let (handle, root) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: Default::default(),
                        size: size(px(1200.), px(820.)),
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
                        s.bots = vec![Bot {
                            name: "default".into(),
                            display_name: "Hermes".into(),
                            model: "m1".into(),
                            ..Default::default()
                        }];
                        s
                    });
                    cx.new(|cx| RootView::with_state(state, window, cx))
                },
            )
        })
        .unwrap();
    let _dir = dir;
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();

    let state = root.read_with(&cx, |r, _| r.state.clone());

    ask(
        &state,
        &mut cx,
        "approval",
        json!({
            "command": "rm -rf build/",
            "description": "Remove the local build output so the next compile starts clean."
        }),
    );
    screenshot(&mut cx, handle, &out.join("inline_approval_prompt.png"));
    assert!(root.read_with(&cx, |r, cx| r.request.read(cx).inline));

    ask(
        &state,
        &mut cx,
        "clarify",
        json!({
            "questions": [
                { "qid": "env", "question": "Which environment?", "choices": ["staging", "production"] },
                { "qid": "detail", "question": "Anything else to note?" }
            ]
        }),
    );
    screenshot(&mut cx, handle, &out.join("inline_clarify_questionnaire.png"));

    ask(
        &state,
        &mut cx,
        "sudo",
        json!({ "prompt": "Password for sudo", "command": "apt install ripgrep" }),
    );
    screenshot(&mut cx, handle, &out.join("modal_sudo_prompt.png"));
    assert!(!root.read_with(&cx, |r, cx| r.request.read(cx).inline));
}