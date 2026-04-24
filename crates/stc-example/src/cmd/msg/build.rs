use super::common::{
    BUILD_COMMAND, MessageTemplate, collect_warnings, git_core_comment_char, print_error,
    print_warnings,
};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn run_build(
    title: String,
    template_file: PathBuf,
    sections_dir: PathBuf,
    output_file: Option<PathBuf>,
    json_output: bool,
) -> i32 {
    let comment_prefix = git_core_comment_char();
    let warnings = collect_warnings(&comment_prefix);

    let message = match build_message(&title, &template_file, &sections_dir, &comment_prefix) {
        Ok(value) => value,
        Err(error) => return print_error(BUILD_COMMAND, &error, json_output),
    };

    finish_build_output(message, output_file, warnings, json_output)
}

fn build_message(
    title: &str,
    template_file: &Path,
    sections_dir: &Path,
    comment_prefix: &str,
) -> Result<String, String> {
    let title = title.trim();
    if title.is_empty() {
        return Err(String::from("title must not be empty"));
    }

    let template = load_template(template_file)?;
    let mut out = String::new();
    out.push_str(title);

    for section in &template.sections {
        let section_path = sections_dir.join(&section.file);
        let content = read_section_file(&section_path, comment_prefix, section.required)?;
        append_section(&mut out, section.heading.trim(), &content);
    }

    out.push('\n');
    Ok(out)
}

fn append_section(out: &mut String, heading: &str, content: &str) {
    out.push_str("\n\n# ");
    out.push_str(heading);
    out.push('\n');
    out.push_str(content);
}

fn finish_build_output(
    out: String,
    output_file: Option<PathBuf>,
    warnings: Vec<String>,
    json_output: bool,
) -> i32 {
    if let Some(path) = output_file {
        match fs::write(&path, &out) {
            Ok(()) => {
                if json_output {
                    let payload = json!({
                        "command": BUILD_COMMAND,
                        "status": "ok",
                        "output_file": path,
                        "warnings": warnings,
                    });
                    println!("{payload}");
                } else {
                    print_warnings(&warnings);
                    println!("wrote commit message: {}", path.display());
                }
                return 0;
            }
            Err(error) => {
                let message = format!("failed writing output file {}: {error}", path.display());
                return print_error(BUILD_COMMAND, &message, json_output);
            }
        }
    }

    if json_output {
        let payload = json!({
            "command": BUILD_COMMAND,
            "status": "ok",
            "message": out,
            "warnings": warnings,
        });
        println!("{payload}");
    } else {
        print_warnings(&warnings);
        print!("{out}");
    }

    0
}

fn load_template(path: &Path) -> Result<MessageTemplate, String> {
    let raw = fs::read_to_string(path)
        .map_err(|error| format!("failed reading {}: {error}", path.display()))?;
    let parsed: MessageTemplate = serde_json::from_str(&raw)
        .map_err(|error| format!("failed parsing {}: {error}", path.display()))?;

    if parsed.sections.is_empty() {
        return Err(format!("template has no sections: {}", path.display()));
    }

    for section in &parsed.sections {
        if section.heading.trim().is_empty() {
            return Err(format!("template has empty heading: {}", path.display()));
        }
        if section.file.trim().is_empty() {
            return Err(format!("template has empty file: {}", path.display()));
        }
    }

    Ok(parsed)
}

fn read_section_file(path: &Path, comment_prefix: &str, required: bool) -> Result<String, String> {
    let raw = fs::read_to_string(path)
        .map_err(|error| format!("failed reading {}: {error}", path.display()))?;

    let content = strip_comment_lines(&raw, comment_prefix).trim().to_string();

    if content.is_empty() {
        if required {
            return Err(format!(
                "required section file has no content after removing comments: {}",
                path.display()
            ));
        }
        return Ok(String::from("- "));
    }

    Ok(content)
}

fn strip_comment_lines(input: &str, comment_prefix: &str) -> String {
    input
        .lines()
        .filter(|line| !line.trim_start().starts_with(comment_prefix))
        .collect::<Vec<_>>()
        .join("\n")
}
