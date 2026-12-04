//! Offscreen PNGs for PRs and the README.
//!
//! ```sh
//! cargo run --bin pr_screenshots --features devtools -- prompts [outdir]
//! cargo run --bin pr_screenshots --features devtools -- readme [outdir]
//! cargo run --bin pr_screenshots --features devtools -- jobs [outdir]
//! ```

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let kind = args.next().unwrap_or_else(|| "prompts".into());
    let out = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| match kind.as_str() {
            "readme" => PathBuf::from("docs/screenshots"),
            _ => env::var("HERMES_BOT_PR_SCREENSHOTS")
                .map(PathBuf::from)
                .unwrap_or_else(|_| PathBuf::from("/opt/cursor/artifacts")),
        });

    match kind.as_str() {
        "prompts" => hermes_bot::ui::devtools::capture_prompt_screenshots(&out),
        "readme" => hermes_bot::ui::devtools::capture_readme_screenshots(&out),
        "jobs" => hermes_bot::ui::devtools::capture_jobs_screenshots(&out),
        other => {
            eprintln!("usage: pr_screenshots [prompts|readme|jobs] [outdir]\nunknown kind: {other}");
            return ExitCode::FAILURE;
        }
    }
    eprintln!("wrote {kind} screenshots to {}", out.display());
    ExitCode::SUCCESS
}
