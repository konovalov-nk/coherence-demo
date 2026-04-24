use serde_json::json;

pub fn run(strict: bool, json_output: bool) -> i32 {
    if json_output {
        let payload = json!({
            "command": "verify",
            "status": "todo",
            "strict": strict,
            "message": "verification pipeline is not implemented yet"
        });
        println!("{payload}");
        return 0;
    }

    println!("[todo] verification pipeline is not implemented yet");
    if strict {
        println!("strict mode enabled");
    }

    0
}
