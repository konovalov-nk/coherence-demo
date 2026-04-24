use serde::Deserialize;
use serde_json::json;
use std::process::Command;

pub const BUILD_COMMAND: &str = "msg build";
pub const LINT_COMMAND: &str = "msg lint";
pub const TEMPLATE_COMMAND: &str = "msg template";

const COMMENT_CHAR_WARNING: &str = "core.commentChar is '#': git commit may strip '# <heading>' lines. Consider: git config core.commentChar ';'";

#[derive(Debug, Deserialize)]
pub(super) struct MessageTemplate {
    pub(super) sections: Vec<TemplateSection>,
}

#[derive(Debug, Deserialize)]
pub(super) struct TemplateSection {
    pub(super) heading: String,
    pub(super) file: String,
    pub(super) required: bool,
}

pub(super) fn collect_warnings(comment_prefix: &str) -> Vec<String> {
    if comment_prefix == "#" {
        vec![String::from(COMMENT_CHAR_WARNING)]
    } else {
        Vec::new()
    }
}

pub(super) fn print_warnings(warnings: &[String]) {
    for warning in warnings {
        eprintln!("warning: {warning}");
    }
}

pub(super) fn print_error(command: &str, message: &str, json_output: bool) -> i32 {
    if json_output {
        let payload = json!({
            "command": command,
            "status": "error",
            "message": message,
        });
        println!("{payload}");
    } else {
        eprintln!("error: {message}");
    }

    2
}

pub(super) fn git_core_comment_char() -> String {
    git_config_get("core.commentChar").unwrap_or_else(|| "#".to_string())
}

fn git_config_get(key: &str) -> Option<String> {
    let output = Command::new("git")
        .args(["config", "--get", key])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let value = String::from_utf8(output.stdout).ok()?;
    let trimmed = value.trim();

    if trimmed.is_empty() {
        return None;
    }

    Some(trimmed.to_string())
}
