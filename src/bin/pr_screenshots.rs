//! Offscreen PNGs of inline approval/clarify vs modal sudo prompts for PRs.
//! Run: `cargo run --bin pr_screenshots --features devtools`

use std::path::PathBuf;

fn main() {
    let out = std::env::var("HERMES_BOT_PR_SCREENSHOTS")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/opt/cursor/artifacts"));
    hermes_bot::ui::devtools::capture_prompt_screenshots(&out);
    eprintln!("wrote screenshots to {}", out.display());
}