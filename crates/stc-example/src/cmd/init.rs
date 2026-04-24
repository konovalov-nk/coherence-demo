use serde_json::json;

pub fn run(base: Option<String>, ticket: Option<String>, json_output: bool) -> i32 {
    if json_output {
        let payload = json!({
            "command": "init",
            "status": "todo",
            "base": base,
            "ticket": ticket,
            "message": "init workflow is not implemented yet"
        });
        println!("{payload}");
        return 0;
    }

    println!("[todo] init workflow is not implemented yet");
    if let Some(base) = base {
        println!("base: {base}");
    }
    if let Some(ticket) = ticket {
        println!("ticket: {ticket}");
    }

    0
}
