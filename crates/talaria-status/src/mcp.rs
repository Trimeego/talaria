//! `talaria mcp`: an MCP server on standard input and output that lets an agent help the user with
//! Talaria (ADR 0018). It explains, opens screens and prepares an issue for the user to submit. It
//! changes no setting, sends no prompt and takes no key.

use std::io::{BufRead, Write};

use serde_json::{json, Value};
use talaria_core::{guide, manage::Panel};

use crate::control::{default_control_path, request, Request};

/// Serves until standard input closes.
pub fn serve() -> u8 {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let ask = |r: Request| rt.block_on(request(&default_control_path(), &r));
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = answer(&line, &ask) {
            if writeln!(out, "{reply}").and_then(|()| out.flush()).is_err() {
                break;
            }
        }
    }
    0
}

/// The reply to one message; none for a notification.
fn answer(line: &str, ask: &dyn Fn(Request) -> Result<Value, String>) -> Option<Value> {
    let error = |id: Value, code: i32, m: &str| {
        Some(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": m } }))
    };
    let Ok(m) = serde_json::from_str::<Value>(line) else {
        return error(Value::Null, -32700, "not JSON");
    };
    let id = m.get("id").filter(|i| !i.is_null())?.clone();
    let result = match m["method"].as_str().unwrap_or_default() {
        "initialize" => json!({
            "protocolVersion": m["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18"),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "talaria", "version": env!("CARGO_PKG_VERSION") },
            "instructions": instructions(in_talaria()),
        }),
        "ping" => json!({}),
        "tools/list" => json!({ "tools": tools() }),
        "tools/call" => {
            let p = &m["params"];
            let (text, failed) =
                match call(p["name"].as_str().unwrap_or_default(), &p["arguments"], ask) {
                    Ok(t) => (t, false),
                    Err(t) => (t, true),
                };
            json!({ "content": [{ "type": "text", "text": text }], "isError": failed })
        }
        _ => return error(id, -32601, "no such method"),
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

/// Whether this server runs inside a Talaria (or Rex) terminal: Claude Code passes its environment
/// on. Added with `--scope user`, the helper also runs in Claude Code started anywhere else.
fn in_talaria() -> bool {
    ["TALARIA_PANE", "REX_BLOCK"]
        .iter()
        .any(|k| std::env::var_os(k).is_some_and(|v| !v.is_empty()))
}

/// Put in the agent's system prompt by clients that show servers' instructions (Claude Code does).
fn instructions(inside: bool) -> String {
    let base = "Talaria is the native Mac app the user runs their Hermes agent sessions and terminals in. Before explaining, configuring or troubleshooting anything about Talaria, read talaria_help (no topic gives the list; topic all gives the whole manual) and answer from it, naming the screen and the exact steps. The user types API keys and passwords into Talaria themselves: never ask for one. No tool here changes a setting or sends a prompt: talaria_open_screen takes the user to the right screen.";
    if inside {
        format!("You are running inside a Talaria terminal, so the user is looking at Talaria now. {base}")
    } else {
        base.to_owned()
    }
}

fn tools() -> Value {
    let topics: Vec<&str> = guide::TOPICS.iter().map(|t| t.id).chain(["all"]).collect();
    let screens: Vec<String> = Panel::ALL.iter().map(|p| p.slug()).collect();
    let tool = |name: &str, about: &str, props: Value, required: Value| {
        json!({ "name": name, "description": about,
            "inputSchema": { "type": "object", "properties": props, "required": required } })
    };
    json!([
        tool("talaria_help", "Talaria's manual: what each feature does, how to set it up and use it, its settings, shortcuts and the talaria command. Without a topic: what Talaria is and the list of topics; all: the whole manual.",
            json!({ "topic": { "type": "string", "enum": topics } }), json!([])),
        tool("talaria_open_screen",
            "Bring Talaria forward on one of its screens, such as providers to connect a model provider or get-started to check the setup. The user does the rest there.",
            json!({ "screen": { "type": "string", "enum": screens } }), json!(["screen"])),
        tool("talaria_sessions", "The user's recent sessions and what each is doing. Titles only.", json!({}), json!([])),
        tool("talaria_report_issue",
            "Prepare a Talaria bug report or request. Returns a link for the user to read, change and submit; nothing is sent. The issue is public: leave out names, code, keys, paths and anything about the user's work.",
            json!({ "title": { "type": "string" }, "body": { "type": "string", "description": "What happened, what was expected, and the steps." } }),
            json!(["title", "body"])),
    ])
}

fn call(
    name: &str,
    args: &Value,
    ask: &dyn Fn(Request) -> Result<Value, String>,
) -> Result<String, String> {
    let arg = |k: &str| args[k].as_str().map(str::trim).filter(|s| !s.is_empty());
    let app = |r: Request| {
        let v = ask(r)?;
        if v["ok"] == true {
            Ok(v)
        } else {
            Err(v["error"].as_str().unwrap_or("Talaria refused.").to_owned())
        }
    };
    match name {
        "talaria_help" => guide::help(arg("topic")),
        "talaria_open_screen" => {
            let screen = arg("screen").ok_or("Say which screen.")?.to_owned();
            app(Request::Screen { screen }).map(|_| "Opened in Talaria.".into())
        }
        "talaria_sessions" => app(Request::Sessions).map(|v| v["sessions"].to_string()),
        "talaria_report_issue" => {
            let (title, body) = arg("title")
                .zip(arg("body"))
                .ok_or("Give a title and a body.")?;
            Ok(format!(
                "Give the user this link to review and submit:\n{}",
                guide::issue_url(title, body)
            ))
        }
        _ => Err("No such tool.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn says(method: &str, params: Value) -> Value {
        let ask = |r: Request| match r {
            Request::Screen { screen } => Ok(json!({ "ok": screen == "providers", "error": "no" })),
            _ => Err("Talaria is not running".to_owned()),
        };
        let m = json!({ "jsonrpc": "2.0", "id": 7, "method": method, "params": params });
        answer(&m.to_string(), &ask).unwrap()
    }

    #[test]
    fn speaks_the_protocol() {
        let r = says("initialize", json!({ "protocolVersion": "2025-03-26" }));
        assert_eq!(r["id"], 7);
        assert_eq!(r["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(
            says("tools/list", json!({}))["result"]["tools"]
                .as_array()
                .unwrap()
                .len(),
            4
        );
        assert_eq!(says("nope", json!({}))["error"]["code"], -32601);
        let note = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
        assert!(answer(note, &|_| Err(String::new())).is_none());
    }

    #[test]
    fn tools_help_and_never_act_on_their_own() {
        let call = |name: &str, args: Value| {
            let r =
                says("tools/call", json!({ "name": name, "arguments": args }))["result"].clone();
            (
                r["isError"] == true,
                r["content"][0]["text"].as_str().unwrap().to_owned(),
            )
        };
        assert!(call("talaria_help", json!({ "topic": "editor" }))
            .1
            .contains("Settings → Editor"));
        assert!(!call("talaria_open_screen", json!({ "screen": "providers" })).0);
        assert!(call("talaria_open_screen", json!({ "screen": "x" })).0);
        assert_eq!(
            call("talaria_sessions", json!({})),
            (true, "Talaria is not running".into())
        );
        let (failed, text) = call("talaria_report_issue", json!({ "title": "t", "body": "b" }));
        assert!(!failed && text.contains("issues/new?title=t"));
        assert!(call("talaria_send", json!({})).0, "no tool sends a prompt");
        assert!(call("talaria_help", json!({})).1.contains("- editor: "));
        assert!(call("talaria_help", json!({ "topic": "all" }))
            .1
            .contains("(shortcuts)"));
    }

    #[test]
    fn says_it_is_in_talaria_only_inside_a_terminal() {
        assert!(instructions(true).starts_with("You are running inside a Talaria terminal"));
        assert!(!instructions(false).contains("inside"));
    }
}
