//! A bot's scheduled jobs (Hermes cron) through `cron.manage`.
//!
//! `list` is how the panel loads. `pause`, `resume`, and `run` take the job
//! id as `name`, the same calls the official desktop makes. Servers that
//! honor `profile` answer a list with `scoped` set and only that bot's jobs.
//! Older ones return one shared store; there, jobs belong to a bot by their
//! `[bot:<name>]` name prefix and untagged jobs to `default`.
//!
//! Current Hermes forwards `pause` and `resume` and rejects `run` with error
//! 4016 (`unknown cron action`). The cron tool itself can run a job, so the
//! panel still asks, and says so when this server can't.

use serde_json::{Value, json};

/// Splits `[bot:<name>] title` into (`Some(name)`, `title`).
pub fn split_bot_tag(name: &str) -> (Option<String>, String) {
    let trimmed = name.trim_start();
    if let Some(rest) = trimmed.strip_prefix("[bot:").or_else(|| trimmed.strip_prefix("[BOT:")) {
        if let Some(end) = rest.find(']') {
            let tag = &rest[..end];
            let valid = !tag.is_empty()
                && tag.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
                && tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
            if valid {
                return (Some(tag.to_ascii_lowercase()), rest[end + 1..].trim().to_string());
            }
        }
    }
    (None, name.trim().to_string())
}

/// The jobs to show for `bot`, reduced to what the panel draws.
pub fn jobs_for_bot(result: &Value, bot: &str) -> Vec<Value> {
    let scoped = result
        .get("scoped")
        .and_then(Value::as_str)
        .is_some_and(|s| s.trim().eq_ignore_ascii_case(bot.trim()));
    let text = |job: &Value, key: &str| job.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
    result
        .get("jobs")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|job| {
            let (tag, title) = split_bot_tag(&text(job, "name"));
            if !scoped && tag.as_deref().unwrap_or("default") != bot.to_ascii_lowercase() {
                return None;
            }
            let paused = job.get("enabled").and_then(Value::as_bool) == Some(false) || text(job, "state") == "paused";
            let error = ["last_error", "last_fire_error", "last_delivery_error"]
                .iter()
                .map(|key| text(job, key))
                .find(|e| !e.is_empty())
                .unwrap_or_default();
            Some(json!({
                "id": text(job, "job_id"),
                "title": if title.is_empty() { text(job, "prompt_preview") } else { title },
                "schedule": text(job, "schedule"),
                "prompt": text(job, "prompt_preview"),
                "nextRunAt": text(job, "next_run_at"),
                "lastRunAt": text(job, "last_run_at"),
                "lastStatus": text(job, "last_status"),
                "deliver": text(job, "deliver"),
                "error": error,
                "paused": paused,
            }))
        })
            .collect()
}

/// What a `run` looks like when this Hermes build doesn't forward it.
pub const RUN_UNSUPPORTED: &str = "This Hermes server can't run a job from here yet. Pause and resume still work.";

/// True when `cron.manage` refused `run` because the gateway doesn't know it.
pub fn run_unsupported(action: &str, code: i64, message: &str) -> bool {
    action == "run" && (code == 4016 || message.to_ascii_lowercase().contains("unknown cron action"))
}

/// Words for a failed `cron.manage` action. `4016` on `run` is the gateway
/// not forwarding that action yet, which is worth a clearer sentence.
pub fn action_failure(action: &str, code: i64, message: &str) -> String {
    if run_unsupported(action, code, message) {
        return RUN_UNSUPPORTED.to_string();
    }
    if message.is_empty() {
        "Couldn't update the job.".into()
    } else {
        message.to_string()
    }
}

/// A cron-tool failure carried inside a successful RPC: `error` set, or
/// `success: false` with nothing else to say.
pub fn body_failure(body: &Value) -> Option<String> {
    if let Some(message) = body.get("error").and_then(Value::as_str).filter(|message| !message.is_empty()) {
        return Some(message.to_string());
    }
    (body.get("success").and_then(Value::as_bool) == Some(false)).then(|| "Couldn't update the job.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_bot_tags() {
        assert_eq!(split_bot_tag("[bot:work] Daily brief"), (Some("work".into()), "Daily brief".into()));
        assert_eq!(split_bot_tag("Plain job"), (None, "Plain job".into()));
        assert_eq!(split_bot_tag("[bot:] x"), (None, "[bot:] x".into()));
    }

    #[test]
    fn scoped_replies_show_every_job() {
        let reply = json!({"scoped": "work", "jobs": [
            {"job_id": "1", "name": "Untagged", "schedule": "every 60m"},
            {"job_id": "2", "name": "[bot:other] Tagged", "schedule": "0 9 * * *", "enabled": false},
        ]});
        let jobs = jobs_for_bot(&reply, "work");
        assert_eq!(jobs.len(), 2);
        assert_eq!(jobs[1]["title"], "Tagged");
        assert_eq!(jobs[1]["paused"], true);
    }

    #[test]
    fn unscoped_replies_filter_by_tag() {
        let reply = json!({"jobs": [
            {"job_id": "1", "name": "Untagged"},
            {"job_id": "2", "name": "[bot:work] Brief", "last_error": "boom"},
            {"job_id": "3", "name": "[bot:finance] Bills"},
        ]});
        let work = jobs_for_bot(&reply, "work");
        assert_eq!(work.len(), 1);
        assert_eq!(work[0]["error"], "boom");
        let default: Vec<_> = jobs_for_bot(&reply, "default").iter().map(|j| j["id"].clone()).collect();
        assert_eq!(default, vec![json!("1")]);
    }

    #[test]
    fn a_refused_run_says_the_server_cant() {
        assert_eq!(action_failure("run", 4016, "unknown cron action: run"), RUN_UNSUPPORTED);
        assert_eq!(action_failure("run", 0, "Unknown cron action: run"), RUN_UNSUPPORTED);
        assert!(!run_unsupported("pause", 4016, "unknown cron action: run"));
        assert_eq!(action_failure("pause", 5023, "no such job"), "no such job");
        assert_eq!(action_failure("pause", 0, ""), "Couldn't update the job.");
    }

    #[test]
    fn a_tool_error_inside_the_reply_is_a_failure() {
        assert_eq!(body_failure(&json!({"success": false, "error": "missing"})).as_deref(), Some("missing"));
        assert_eq!(body_failure(&json!({"success": false})).as_deref(), Some("Couldn't update the job."));
        assert_eq!(body_failure(&json!({"success": true, "job": {}})), None);
    }
}
