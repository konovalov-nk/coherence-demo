use super::common::{
    TEMPLATE_COMMAND, collect_warnings, git_core_comment_char, print_error, print_warnings,
};
use super::defaults;
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn run_template(
    dir: PathBuf,
    template_file: PathBuf,
    force: bool,
    json_output: bool,
) -> i32 {
    let comment_prefix = git_core_comment_char();
    let warnings = collect_warnings(&comment_prefix);

    let created = match create_template_scaffold(&dir, &template_file, force, &comment_prefix) {
        Ok(paths) => paths,
        Err(error) => return print_error(TEMPLATE_COMMAND, &error, json_output),
    };

    print_template_output(
        &dir,
        &template_file,
        &comment_prefix,
        created,
        warnings,
        json_output,
    )
}

fn create_template_scaffold(
    dir: &Path,
    template_file: &Path,
    force: bool,
    comment_prefix: &str,
) -> Result<Vec<String>, String> {
    ensure_parent_dir(template_file)?;
    ensure_dir(dir)?;

    let mut created = Vec::new();

    let files = [
        (
            dir.join("context.md"),
            make_template_file(defaults::context_template(), comment_prefix),
        ),
        (
            dir.join("why.md"),
            make_template_file(defaults::why_template(), comment_prefix),
        ),
        (
            dir.join("verify.md"),
            make_template_file(defaults::verify_template(), comment_prefix),
        ),
        (
            dir.join("refs.md"),
            make_template_file(defaults::refs_template(), comment_prefix),
        ),
    ];

    for (path, content) in files {
        write_file_guarded(&path, &content, force)?;
        created.push(path.display().to_string());
    }

    write_file_guarded(template_file, defaults::template_json(), force)?;
    created.push(template_file.display().to_string());

    Ok(created)
}

fn ensure_parent_dir(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("failed creating {}: {error}", parent.display()))?;
    }
    Ok(())
}

fn ensure_dir(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|error| format!("failed creating {}: {error}", path.display()))
}

fn write_file_guarded(path: &Path, content: &str, force: bool) -> Result<(), String> {
    if path.exists() && !force {
        return Err(format!(
            "file already exists: {} (use --force to overwrite)",
            path.display()
        ));
    }

    fs::write(path, content).map_err(|error| format!("failed writing {}: {error}", path.display()))
}

fn print_template_output(
    dir: &Path,
    template_file: &Path,
    comment_prefix: &str,
    created: Vec<String>,
    warnings: Vec<String>,
    json_output: bool,
) -> i32 {
    if json_output {
        let payload = json!({
            "command": TEMPLATE_COMMAND,
            "status": "ok",
            "dir": dir,
            "template_file": template_file,
            "files": created,
            "comment_prefix": comment_prefix,
            "warnings": warnings,
        });
        println!("{payload}");
        return 0;
    }

    print_warnings(&warnings);
    println!("created template files");
    for path in created {
        println!("- {path}");
    }
    println!("comment prefix: {comment_prefix}");

    0
}

fn make_template_file(help_text: &str, comment_prefix: &str) -> String {
    help_text
        .lines()
        .map(|line| {
            if line.is_empty() {
                comment_prefix.to_string()
            } else {
                format!("{comment_prefix} {line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n\n"
}
