mod build;
mod common;
mod defaults;
mod template;

use serde_json::json;
use std::path::PathBuf;

pub fn run_build(
    title: String,
    template_file: PathBuf,
    sections_dir: PathBuf,
    output_file: Option<PathBuf>,
    json_output: bool,
) -> i32 {
    build::run_build(title, template_file, sections_dir, output_file, json_output)
}

pub fn run_template(dir: PathBuf, template_file: PathBuf, force: bool, json_output: bool) -> i32 {
    template::run_template(dir, template_file, force, json_output)
}

pub fn run_lint(file: Option<String>, json_output: bool) -> i32 {
    if json_output {
        let payload = json!({
            "command": common::LINT_COMMAND,
            "status": "todo",
            "file": file,
            "message": "message linter is not implemented yet"
        });
        println!("{payload}");
        return 0;
    }

    println!("[todo] message linter is not implemented yet");
    if let Some(file) = file {
        println!("file: {file}");
    }

    0
}
