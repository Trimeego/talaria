//! Slash commands: parsing what the user typed, running it on the gateway, and reading what comes back.
//!
//! Follows the gateway's own contract (`slash.exec`, falling back to `command.dispatch`) so commands,
//! skills and plugins the profile defines work without this client knowing them.

use talaria_protocol::{
    methods::{CommandDispatch, CompleteSlash, SlashExec},
    types::{
        CommandDispatchParams, CommandDispatchResult, CompleteSlashParams, CompletionItem,
        DispatchType, SlashExecParams, SlashExecResult,
    },
};

use crate::{error::GatewayError, supervisor::Supervisor};

/// A typed `/name arg` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed {
    /// Lower-cased, without the slash. Never empty.
    pub name: String,
    pub arg: String,
}

/// `/` at position 0 then a bare name. `/usr/local` (a second slash) and `run /clean` are prose.
pub fn looks_like_command(text: &str) -> bool {
    let Some(rest) = text.strip_prefix('/') else {
        return false;
    };
    match rest.find(char::is_whitespace) {
        Some(i) => !rest[..i].contains('/'),
        None => !rest.contains('/'),
    }
}

/// Splits like the gateway does: the name ends at the first whitespace; the argument keeps its
/// interior (indentation, blank lines) and loses only its outer whitespace.
pub fn parse(text: &str) -> Option<Parsed> {
    if !looks_like_command(text) {
        return None;
    }
    let rest = text.trim_start_matches('/');
    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let name = rest[..end].to_lowercase();
    if name.is_empty() {
        return None;
    }
    Some(Parsed {
        name,
        arg: rest[end..].trim().to_owned(),
    })
}

/// What the gateway wants done with a command's result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Directive {
    /// Text to show; nothing is sent to the model.
    Output(String),
    /// Run this other command instead.
    Alias(String),
    /// Put this text in the composer for the user to edit.
    Prefill {
        message: String,
        notice: Option<String>,
    },
    /// Send `message` to the agent. Show `display`, never `message`, which may be skill scaffolding.
    Send {
        message: String,
        display: Option<String>,
        notice: Option<String>,
    },
}

/// A command's result: a directive, plus a warning the worker attached to plain output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub directive: Directive,
    pub warning: Option<String>,
}

fn nonblank(s: Option<String>) -> Option<String> {
    s.filter(|t| !t.trim().is_empty())
}

fn directive(
    kind: Option<DispatchType>,
    output: Option<String>,
    target: Option<String>,
    message: Option<String>,
    notice: Option<String>,
    display: Option<String>,
) -> Option<Directive> {
    Some(match kind {
        None | Some(DispatchType::Exec) | Some(DispatchType::Plugin) => {
            Directive::Output(output.unwrap_or_default())
        }
        Some(DispatchType::Alias) => Directive::Alias(target?),
        Some(DispatchType::Prefill) => Directive::Prefill {
            message: message?,
            notice: nonblank(notice),
        },
        Some(DispatchType::Send) | Some(DispatchType::Skill) => Directive::Send {
            message: message?,
            display: nonblank(display),
            notice: nonblank(notice),
        },
    })
}

fn from_exec(r: SlashExecResult) -> Option<Outcome> {
    let warning = nonblank(r.warning);
    Some(Outcome {
        directive: directive(r.type_, r.output, r.target, r.message, r.notice, r.display)?,
        warning,
    })
}

fn from_dispatch(r: CommandDispatchResult) -> Option<Outcome> {
    Some(Outcome {
        directive: directive(
            Some(r.type_),
            r.output,
            r.target,
            r.message,
            r.notice,
            r.display,
        )?,
        warning: None,
    })
}

fn is_not_a_dispatch_command(e: &GatewayError) -> bool {
    e.to_string().contains("not a quick/plugin/")
}

/// Runs `/name arg`: `slash.exec` first; if the worker fails, `command.dispatch` for skill, send and
/// alias directives, keeping the worker's error when dispatch has nothing to add.
pub async fn run(
    sup: &Supervisor,
    session_id: &str,
    parsed: &Parsed,
) -> Result<Outcome, GatewayError> {
    let command = if parsed.arg.is_empty() {
        parsed.name.clone()
    } else {
        format!("{} {}", parsed.name, parsed.arg)
    };
    let exec = sup
        .call::<SlashExec>(&SlashExecParams {
            session_id: session_id.to_owned(),
            command,
            profile: None,
        })
        .await;
    let exec_err = match exec {
        Ok(r) => {
            return from_exec(r).ok_or_else(|| GatewayError::Malformed {
                method: "slash.exec".into(),
                detail: "a directive was missing its required field".into(),
            })
        }
        // A closed connection is not the worker's fault; dispatch cannot help.
        Err(e @ GatewayError::Closed) => return Err(e),
        Err(e) => e,
    };
    let dispatched = sup
        .call::<CommandDispatch>(&CommandDispatchParams {
            name: parsed.name.clone(),
            arg: Some(parsed.arg.clone()).filter(|a| !a.is_empty()),
            session_id: Some(session_id.to_owned()),
            profile: None,
        })
        .await;
    match dispatched {
        Ok(r) => from_dispatch(r).ok_or_else(|| GatewayError::Malformed {
            method: "command.dispatch".into(),
            detail: "a directive was missing its required field".into(),
        }),
        Err(e) if is_not_a_dispatch_command(&e) => Err(exec_err),
        Err(e) => Err(e),
    }
}

/// Commands that only make sense in a terminal, or that Talaria has not built a screen for yet.
/// Running them on the gateway would do nothing useful (or something confusing), so say so instead.
const NOT_IN_TALARIA: &[&str] = &[
    "busy",
    "clear",
    "copy",
    "cron",
    "exit",
    "footer",
    "gateway",
    "image",
    "indicator",
    "paste",
    "platforms",
    "plugins",
    "quit",
    "redraw",
    "reload",
    "restart",
    "rewind",
    "sb",
    "set-home",
    "sethome",
    "snap",
    "snapshot",
    "statusbar",
    "toolsets",
    "update",
    "verbose",
    "worktree",
];

/// A reason a command is not run, if Talaria does not run it.
pub fn not_in_talaria(name: &str) -> Option<String> {
    NOT_IN_TALARIA
        .contains(&name)
        .then(|| format!("/{name} is not available in Talaria."))
}

/// Completions for a `/` token: the items, and the column an accepted item replaces from.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Completions {
    pub items: Vec<Candidate>,
    pub replace_from: usize,
}

/// One popover row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// What replaces the typed token when accepted.
    pub text: String,
    /// What the row shows (the command's name; falls back to `text`).
    pub display: String,
    /// A short description.
    pub meta: String,
    /// "command" or "skill", when the gateway says.
    pub kind: Option<String>,
}

impl From<CompletionItem> for Candidate {
    fn from(i: CompletionItem) -> Self {
        Self {
            display: if i.display.is_empty() {
                i.text.clone()
            } else {
                i.display
            },
            text: i.text,
            meta: i.meta,
            kind: i.kind,
        }
    }
}

pub async fn complete(
    sup: &Supervisor,
    session_id: Option<&str>,
    text: &str,
) -> Result<Completions, GatewayError> {
    let r = sup
        .call::<CompleteSlash>(&CompleteSlashParams {
            text: Some(text.to_owned()),
            session_id: session_id.map(str::to_owned),
            profile: None,
        })
        .await?;
    Ok(Completions {
        items: r.items.into_iter().map(Into::into).collect(),
        replace_from: r.replace_from.map_or(0, |n| n.max(0) as usize),
    })
}

/// Replaces the text from `replace_from` (a character column, as the gateway counts) with `item`,
/// adding a space after a command so its argument can follow.
pub fn accept(typed: &str, c: &Completions, item: &Candidate) -> String {
    let keep: String = typed.chars().take(c.replace_from).collect();
    let mut out = format!("{keep}{}", item.text);
    // `@file:` and `src/` continue: leave the cursor in them so the next completion narrows.
    let continues = item.text.ends_with(':') || item.text.ends_with('/');
    if !out.ends_with(char::is_whitespace) && !continues {
        out.push(' ');
    }
    out
}

/// The `@` reference being typed at the end of `text` (`@file:src/ma`), if any.
pub fn at_token(text: &str) -> Option<&str> {
    if text.ends_with(char::is_whitespace) || text.starts_with('/') {
        return None;
    }
    let start = text
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_whitespace())
        .map_or(0, |(i, c)| i + c.len_utf8());
    let tok = &text[start..];
    tok.starts_with('@').then_some(tok)
}

/// Whether the composer should ask for completions: a `/command`, or an `@` reference.
pub fn wants_completion(text: &str) -> bool {
    completing(text) || at_token(text).is_some()
}

/// Completions for whatever is being typed: `complete.slash` for a command, `complete.path` for an
/// `@` reference (files and folders under the session's folder, `@diff`, `@url:` and the like).
pub async fn complete_any(
    sup: &Supervisor,
    session_id: Option<&str>,
    text: &str,
) -> Result<Completions, GatewayError> {
    if completing(text) {
        return complete(sup, session_id, text).await;
    }
    let Some(word) = at_token(text) else {
        return Ok(Completions::default());
    };
    let r = sup
        .call::<talaria_protocol::methods::CompletePath>(
            &talaria_protocol::types::CompletePathParams {
                word: Some(word.to_owned()),
                session_id: session_id.map(str::to_owned),
                ..Default::default()
            },
        )
        .await?;
    Ok(Completions {
        items: r.items.into_iter().map(Into::into).collect(),
        replace_from: text.chars().count() - word.chars().count(),
    })
}

/// Whether to ask for completions: a `/command` being typed, or its first argument word (`/model hi`).
pub fn completing(text: &str) -> bool {
    text.starts_with('/') && !text.contains('\n') && text.matches(' ').count() <= 1
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::*;

    #[test]
    fn an_at_reference_at_the_end_is_completed_and_continues_when_it_is_a_prefix() {
        assert_eq!(at_token("look at @sr"), Some("@sr"));
        assert_eq!(at_token("@file:src/ma"), Some("@file:src/ma"));
        assert_eq!(at_token("mail me@x.com "), None, "finished word");
        assert_eq!(at_token("no reference"), None);
        assert_eq!(
            at_token("/model @x"),
            None,
            "commands complete their own way"
        );
        assert_eq!(at_token("héllo @é"), Some("@é"));
        let c = Completions {
            items: vec![],
            replace_from: 8,
        };
        let item = |t: &str| Candidate {
            text: t.into(),
            display: t.into(),
            meta: String::new(),
            kind: None,
        };
        assert_eq!(accept("look at @fi", &c, &item("@file:")), "look at @file:");
        assert_eq!(
            accept("look at @sr", &c, &item("@folder:src/")),
            "look at @folder:src/"
        );
        assert_eq!(
            accept("look at @sl", &c, &item("@file:src/slash.rs")),
            "look at @file:src/slash.rs "
        );
        assert!(wants_completion("see @") && wants_completion("/mo") && !wants_completion("hi"));
    }

    #[test]
    fn only_a_leading_bare_name_is_a_command() {
        for yes in ["/model", "/model gpt", "/goal fix\nthe leak", "/"] {
            assert!(looks_like_command(yes), "{yes}");
        }
        for no in ["/usr/local/bin", "run /clean", "hello", "", " /model"] {
            assert!(!looks_like_command(no), "{no}");
        }
        // A path as an argument is fine; only the name is checked.
        assert!(looks_like_command("/open /usr/local"));
    }

    #[test]
    fn parse_lowercases_the_name_and_keeps_the_argument_interior() {
        let p = parse("/GOAL  ship it\n\n  indented\n").unwrap();
        assert_eq!(p.name, "goal");
        assert_eq!(p.arg, "ship it\n\n  indented");
        assert_eq!(parse("/model").unwrap().arg, "");
        assert_eq!(parse("/"), None);
        assert_eq!(parse("/ words"), None);
        assert_eq!(parse("not a command"), None);
    }

    fn exec(v: Value) -> Option<Outcome> {
        from_exec(serde_json::from_value::<SlashExecResult>(v).unwrap())
    }

    #[test]
    fn plain_output_carries_its_warning_and_typed_results_become_directives() {
        let o = exec(json!({ "output": "hello", "warning": "careful" })).unwrap();
        assert_eq!(o.directive, Directive::Output("hello".into()));
        assert_eq!(o.warning.as_deref(), Some("careful"));
        assert_eq!(
            exec(json!({ "type": "alias", "target": "branch" }))
                .unwrap()
                .directive,
            Directive::Alias("branch".into())
        );
        assert_eq!(
            exec(json!({ "type": "prefill", "message": "old text", "notice": "  " }))
                .unwrap()
                .directive,
            Directive::Prefill {
                message: "old text".into(),
                notice: None
            }
        );
        // A skill is shown by its display, and its message is only for the model.
        assert_eq!(
            exec(json!({ "type": "skill", "name": "work", "message": "BODY", "display": "/work fix" }))
                .unwrap()
                .directive,
            Directive::Send {
                message: "BODY".into(),
                display: Some("/work fix".into()),
                notice: None
            }
        );
        // A directive without its required field is refused, not guessed at.
        assert!(exec(json!({ "type": "alias" })).is_none());
        assert!(exec(json!({ "type": "send" })).is_none());
    }

    #[test]
    fn accepting_replaces_from_the_column_and_adds_a_space() {
        let c = Completions {
            items: vec![],
            replace_from: 0,
        };
        let item = Candidate {
            text: "/model".into(),
            display: "/model".into(),
            meta: String::new(),
            kind: None,
        };
        assert_eq!(accept("/mo", &c, &item), "/model ");
        let c = Completions {
            items: vec![],
            replace_from: 7,
        };
        let sub = Candidate {
            text: "high".into(),
            ..item.clone()
        };
        assert_eq!(accept("/model hi", &c, &sub), "/model high ");
        assert_eq!(
            accept("/mo", &c, &item),
            "/mo/model ",
            "past the end keeps all typed text"
        );
    }

    #[test]
    fn a_real_completion_replaces_after_the_slash_with_a_slashless_name() {
        // Observed on a real gateway: "/mo" -> replace_from 1, items like "model" (display "/model").
        let c = Completions {
            items: vec![],
            replace_from: 1,
        };
        let item = Candidate {
            text: "model".into(),
            display: "/model".into(),
            meta: String::new(),
            kind: Some("command".into()),
        };
        assert_eq!(accept("/mo", &c, &item), "/model ");
        let c = Completions {
            items: vec![],
            replace_from: 11,
        };
        let sub = Candidate {
            text: "high".into(),
            ..item
        };
        assert_eq!(accept("/reasoning h", &c, &sub), "/reasoning high ");
    }

    #[test]
    fn terminal_only_commands_are_refused_with_a_reason_and_others_are_not() {
        assert_eq!(
            not_in_talaria("clear").as_deref(),
            Some("/clear is not available in Talaria.")
        );
        assert!(not_in_talaria("model").is_none() && not_in_talaria("goal").is_none());
    }

    #[test]
    fn completion_is_asked_for_only_while_typing_a_command_or_its_first_word() {
        assert!(completing("/"));
        assert!(completing("/mod"));
        assert!(completing("/model hi"));
        assert!(!completing("/model high effort"));
        assert!(!completing("hello /mod"));
        assert!(!completing("/goal\nmore"));
    }
}
