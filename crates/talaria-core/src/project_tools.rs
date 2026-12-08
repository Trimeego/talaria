//! Project tools (ADR 0015): command-line runners a project uses, such as a dev-environment runner
//! that starts a project's containers and follows their logs. Talaria knows nothing about any
//! particular runner: everything specific (the marker file that says a project uses it, the
//! program, its commands) lives in the user's own `project-tools.json` beside the state file.
//!
//! A project uses a tool when the tool's marker exists in one of its folders or a folder above,
//! below the home folder; the marker is only checked for existence, never read (such files may
//! sit beside secrets). Each action runs in a titled Talaria terminal at that root, typed into the
//! login shell so the user's environment hooks apply; the program is always called by the
//! absolute path the user pinned, never found on PATH. Commands and their output are never logged.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

/// The file's name, beside Talaria's state file.
pub const FILE_NAME: &str = "project-tools.json";

/// What an action is for: decides its section and order in the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Start,
    Stop,
    Restart,
    Logs,
    Attach,
    Check,
    #[default]
    Other,
}

/// One command of a tool: a menu label and the arguments after the program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolAction {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub role: Role,
    pub argv: Vec<String>,
    /// Run without a terminal: its state shows under the project, and a failure offers to run it
    /// again in a terminal (it cannot answer questions in the background).
    #[serde(default)]
    pub background: bool,
    /// Offered only while the tool's `running` check says it is running (logs, a shell inside).
    #[serde(default)]
    pub when_running: bool,
}

/// How to build the program from source when no copy is found: `argv` runs in `source` (absolute,
/// `~/…`, or relative to the project's root) with `GOBIN` set to the install folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Build {
    pub source: String,
    pub argv: Vec<String>,
}

/// The program: where copies may already be, where a build goes, how to ask its version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Program {
    /// The program's file name.
    pub name: String,
    /// Places a copy may already be (absolute or `~/…`).
    #[serde(default)]
    pub candidates: Vec<String>,
    /// The folder a build installs into (absolute or `~/…`); `~/.local/bin` by default.
    #[serde(default)]
    pub install_dir: Option<String>,
    /// Arguments that print its version (run without a shell, with a short timeout).
    #[serde(default)]
    pub version: Vec<String>,
    #[serde(default)]
    pub build: Option<Build>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tool {
    pub id: String,
    /// What the menu calls it ("Dev environment").
    pub name: String,
    /// A path relative to a project folder whose existence says the project uses this tool.
    pub marker: String,
    pub program: Program,
    #[serde(default)]
    pub actions: Vec<ToolAction>,
    /// Arguments that ask whether it is running in the project: exit status 0 means it is. Run
    /// like a background action (in the root, through direnv), with nothing read from it.
    #[serde(default)]
    pub running: Vec<String>,
    /// Arguments after the program that start its MCP server on stdio (ADR 0021), run like a
    /// background action. Empty: no server.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mcp: Vec<String>,
    /// The server's MCP App to show as the tool's dashboard (`ui://…`); needs `mcp`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    /// A read-only tool of the server that Talaria calls by itself for the project's state dot
    /// (ADR 0021 amendment, `mcp_app::Summary`); needs `mcp`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

impl Tool {
    /// The dashboard's resource, when the tool has a server to read it from.
    pub fn dashboard(&self) -> Option<&str> {
        self.app.as_deref().filter(|_| !self.mcp.is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub tools: Vec<Tool>,
}

/// A token safe to type into a shell inside single quotes: no control characters (a newline would
/// submit the line early), not empty, not too long.
fn clean(t: &str) -> bool {
    !t.is_empty() && t.len() <= 500 && !t.chars().any(char::is_control)
}

/// An id or a file name: letters, digits, `-`, `_`, `.`.
fn plain(t: &str) -> bool {
    !t.is_empty()
        && t.len() <= 64
        && !t.starts_with('.')
        && t.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
}

impl Config {
    /// Reads the file's text and checks every tool; a bad tool is an error naming it (the text
    /// itself is never shown or logged).
    pub fn parse(text: &str) -> Result<Config, String> {
        let c: Config = serde_json::from_str(text)
            .map_err(|e| format!("{FILE_NAME} could not be read (line {}).", e.line()))?;
        for t in &c.tools {
            let bad = |what: &str| Err(format!("{FILE_NAME}: “{}” has {what}.", t.name));
            if !plain(&t.id) || t.name.trim().is_empty() || !clean(&t.name) {
                return bad("an id or name Talaria cannot use");
            }
            let m = Path::new(&t.marker);
            if !clean(&t.marker)
                || m.is_absolute()
                || m.components()
                    .any(|c| matches!(c, std::path::Component::ParentDir))
            {
                return bad("a marker that is not a plain relative path");
            }
            if !plain(&t.program.name) {
                return bad("a program name Talaria cannot use");
            }
            let argvs = t
                .actions
                .iter()
                .map(|a| &a.argv)
                .chain(std::iter::once(&t.program.version))
                .chain(std::iter::once(&t.running))
                .chain(std::iter::once(&t.mcp))
                .chain(t.program.build.iter().map(|b| &b.argv));
            for argv in argvs {
                if argv.iter().any(|a| !clean(a)) {
                    return bad("a command with a character Talaria cannot type");
                }
            }
            for a in &t.actions {
                if !plain(&a.id) || !clean(&a.label) || a.argv.is_empty() {
                    return bad("an action without an id, label or command");
                }
            }
            if let Some(app) = &t.app {
                if t.mcp.is_empty() || !app.starts_with("ui://") || app.len() <= 5 || !clean(app) {
                    return bad("an app that is not a ui:// resource of its MCP server");
                }
            }
            if let Some(s) = &t.summary {
                let name_ok = !s.is_empty()
                    && s.len() <= 128
                    && s.bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"-_./".contains(&c));
                // Only a dashboard asks the user to allow the server, so a summary needs one.
                if t.dashboard().is_none() || !name_ok {
                    return bad("a summary without a dashboard, or not a tool name of its server");
                }
            }
            if let Some(b) = &t.program.build {
                if !clean(&b.source) || b.argv.is_empty() {
                    return bad("a build without a source folder or command");
                }
            }
        }
        Ok(c)
    }

    pub fn tool(&self, id: &str) -> Option<&Tool> {
        self.tools.iter().find(|t| t.id == id)
    }
}

/// `~/…` with the home folder, else the path as is.
pub fn expand(path: &str, home: &Path) -> PathBuf {
    match path.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None => PathBuf::from(path),
    }
}

/// The folder a tool's marker was found in: `folder` or the nearest folder above it, stopping
/// below `home` (and never at `/`). Existence only.
pub fn find_root(marker: &str, folder: &Path, home: &Path) -> Option<PathBuf> {
    let mut dir = Some(folder);
    while let Some(d) = dir {
        if d == home || d.parent().is_none() || !d.starts_with(home) {
            return None;
        }
        if d.join(marker).exists() {
            return Some(d.to_path_buf());
        }
        dir = d.parent();
    }
    None
}

/// A token single-quoted for a POSIX shell.
pub fn quote(t: &str) -> String {
    format!("'{}'", t.replace('\'', r"'\''"))
}

/// The line typed into the terminal: the pinned program by its absolute path, then the arguments,
/// each quoted. None when the program path is not absolute or a token is unsafe.
pub fn command_line(program: &Path, argv: &[String]) -> Option<String> {
    let p = program.to_str()?;
    if !program.is_absolute() || !clean(p) || argv.iter().any(|a| !clean(a)) {
        return None;
    }
    let mut line = quote(p);
    for a in argv {
        line.push(' ');
        line.push_str(&quote(a));
    }
    Some(line)
}

/// The line that builds the program: in its source folder, installing into `install_dir`.
pub fn build_line(build: &Build, root: &Path, install_dir: &Path, home: &Path) -> Option<String> {
    let source = expand(&build.source, home);
    let source = if source.is_absolute() {
        source
    } else {
        root.join(source)
    };
    let (s, i) = (source.to_str()?, install_dir.to_str()?);
    if !source.is_absolute() || !install_dir.is_absolute() || !clean(s) || !clean(i) {
        return None;
    }
    if build.argv.iter().any(|a| !clean(a)) {
        return None;
    }
    let args: Vec<String> = build.argv.iter().map(|a| quote(a)).collect();
    Some(format!(
        "cd {} && mkdir -p {} && GOBIN={} {}",
        quote(s),
        quote(i),
        quote(i),
        args.join(" ")
    ))
}

/// The line a background run hands to a login shell (`$SHELL -lc`, for the user's PATH): the
/// command, through `direnv exec <root>` when the root has an `.envrc` and direnv is given, so the
/// project's environment applies as it would in a terminal there.
pub fn background_line(
    program: &Path,
    argv: &[String],
    root: &Path,
    direnv: Option<&Path>,
) -> Option<String> {
    let (cd, run) = background_parts(program, argv, root, direnv)?;
    Some(format!("{cd} && {run}"))
}

/// The line that starts a tool's MCP server (ADR 0021): a background line whose last step replaces
/// the shell (`exec`), so the server is the process Talaria started and stops.
pub fn server_line(
    program: &Path,
    argv: &[String],
    root: &Path,
    direnv: Option<&Path>,
) -> Option<String> {
    if argv.is_empty() {
        return None;
    }
    let (cd, run) = background_parts(program, argv, root, direnv)?;
    Some(format!("{cd} && exec {run}"))
}

fn background_parts(
    program: &Path,
    argv: &[String],
    root: &Path,
    direnv: Option<&Path>,
) -> Option<(String, String)> {
    let line = command_line(program, argv)?;
    let r = root.to_str()?;
    if !root.is_absolute() || !clean(r) {
        return None;
    }
    let cd = format!("cd {}", quote(r));
    match direnv {
        Some(d) if root.join(".envrc").exists() => {
            let d = d.to_str()?;
            if !Path::new(d).is_absolute() || !clean(d) {
                return None;
            }
            Some((cd, format!("{} exec {} {line}", quote(d), quote(r))))
        }
        _ => Some((cd, line)),
    }
}

/// direnv, where Homebrew or a manual install puts it.
pub fn find_direnv() -> Option<PathBuf> {
    ["/opt/homebrew/bin/direnv", "/usr/local/bin/direnv"]
        .into_iter()
        .map(PathBuf::from)
        .find(|p| is_executable(p))
}

/// A background run's state, by the root it runs in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Run {
    Running {
        label: String,
    },
    /// Finished well; lines it printed that look like warnings (at most `MAX_WARNINGS`), shown
    /// under it and never logged.
    Done {
        label: String,
        warnings: Vec<String>,
    },
    /// The last line it printed (shown, never logged), and the line to run in a terminal instead.
    Failed {
        label: String,
        last_line: String,
        terminal_label: String,
        command: String,
    },
}

/// How many warning lines a finished run keeps.
pub const MAX_WARNINGS: usize = 3;

/// Whether a line a background run printed reads as a warning: its first word (after any leading
/// symbols or brackets) is "warning", "warn" or "deprecated", or it starts with a warning sign.
pub fn is_warning(line: &str) -> bool {
    let t = line.trim_start();
    if t.starts_with('⚠') {
        return true;
    }
    let word = t
        .trim_start_matches(|c: char| !c.is_alphanumeric())
        .chars()
        .take_while(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase();
    matches!(
        word.as_str(),
        "warning" | "warnings" | "warn" | "deprecated"
    )
}

/// Whether a line says the program itself is out of date (older than its source, stale, needs a
/// rebuild), so Talaria can offer to rebuild it.
pub fn says_out_of_date(line: &str) -> bool {
    let t = line.to_ascii_lowercase();
    [
        "out of date",
        "out-of-date",
        "outdated",
        "older than",
        "stale",
        "rebuild",
    ]
    .iter()
    .any(|w| t.contains(w))
}

/// The line that rebuilds `tool`'s program, or None when it has no build. It installs where the
/// pinned copy is (when that copy has the program's name), so the copy Talaria calls is replaced;
/// otherwise into the install folder.
pub fn rebuild_line(
    tool: &Tool,
    pinned: Option<&Path>,
    root: &Path,
    home: &Path,
) -> Option<String> {
    let build = tool.program.build.as_ref()?;
    let dir = pinned
        .filter(|p| p.file_name().and_then(|n| n.to_str()) == Some(tool.program.name.as_str()))
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or_else(|| install_dir(&tool.program, home));
    build_line(build, root, &dir, home)
}

/// A terminal's label for an action: "<label> · <project>".
pub fn terminal_label(action: &str, project: &str) -> String {
    format!("{action} · {project}")
}

/// A copy of a tool's program found on this Mac, with the first line of its version answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub path: PathBuf,
    pub version: Option<String>,
}

/// What the app knows about project tools: shared by every profile on this Mac.
#[derive(Debug, Clone, Default)]
pub struct ToolsView {
    /// None while unread; Err(message) when the file is broken. No file is an empty config.
    pub config: Option<Result<Config, String>>,
    /// The program each tool is called by, by tool id (the user's choice; kept in Talaria's state).
    pub pins: BTreeMap<String, PathBuf>,
    /// Copies found when last looked, by tool id.
    pub candidates: BTreeMap<String, Vec<Candidate>>,
    /// A project folder → the tool it uses and the root the marker is in (None: none found).
    pub roots: BTreeMap<String, Option<(String, PathBuf)>>,
    /// Background runs, by the root they run in.
    pub runs: BTreeMap<PathBuf, Run>,
    /// Whether the tool is running in a root, by its `running` check (absent: not known yet, or
    /// the tool has no check).
    pub up: BTreeMap<PathBuf, bool>,
}

impl ToolsView {
    pub fn config(&self) -> Option<&Config> {
        self.config.as_ref().and_then(|c| c.as_ref().ok())
    }

    /// The tool (and its root) for the first of `folders` that has one.
    pub fn for_folders<'a>(&'a self, folders: &[String]) -> Option<(&'a Tool, &'a Path)> {
        let cfg = self.config()?;
        folders.iter().find_map(|f| {
            let (id, root) = self.roots.get(f)?.as_ref()?;
            Some((cfg.tool(id)?, root.as_path()))
        })
    }

    /// Whether an action is offered in `root` now: one that needs the tool running waits for its
    /// check to say so (a tool without a check offers everything).
    pub fn offers(&self, tool: &Tool, action: &ToolAction, root: &Path) -> bool {
        !action.when_running || tool.running.is_empty() || self.up.get(root) == Some(&true)
    }

    /// The tool whose root this is.
    pub fn tool_at(&self, root: &Path) -> Option<&Tool> {
        let cfg = self.config()?;
        self.roots
            .values()
            .flatten()
            .find(|(_, r)| r == root)
            .and_then(|(id, _)| cfg.tool(id))
    }

    /// The pinned program of `tool`, while it is still there.
    pub fn pinned(&self, tool: &str) -> Option<&Path> {
        self.pins
            .get(tool)
            .map(PathBuf::as_path)
            .filter(|p| is_executable(p))
    }
}

pub fn is_executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// Where copies of `program` may be: its candidates, then the install folder, without repeats.
pub fn candidate_paths(program: &Program, home: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let install = install_dir(program, home).join(&program.name);
    for p in program
        .candidates
        .iter()
        .map(|c| expand(c, home))
        .chain(std::iter::once(install))
    {
        if p.is_absolute() && !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// The folder a build installs into.
pub fn install_dir(program: &Program, home: &Path) -> PathBuf {
    program
        .install_dir
        .as_deref()
        .map(|d| expand(d, home))
        .filter(|d| d.is_absolute())
        .unwrap_or_else(|| home.join(".local/bin"))
}

/// The actions in menu order: start, restart, stop; logs; attach; others; check.
pub fn ordered(actions: &[ToolAction]) -> Vec<&ToolAction> {
    let rank = |r: Role| match r {
        Role::Start => 0,
        Role::Restart => 1,
        Role::Stop => 2,
        Role::Logs => 3,
        Role::Attach => 4,
        Role::Other => 5,
        Role::Check => 6,
    };
    let mut v: Vec<&ToolAction> = actions.iter().collect();
    v.sort_by_key(|a| rank(a.role));
    v
}

#[cfg(test)]
mod tests {
    #[test]
    fn out_of_date_lines_are_recognised() {
        assert!(super::says_out_of_date(
            "warning: this copy is older than its source; rebuild it"
        ));
        assert!(super::says_out_of_date("WARN binary is stale"));
        assert!(!super::says_out_of_date("warning: disk is 90% full"));
    }

    #[test]
    fn warning_lines_are_recognised() {
        for l in [
            "warning: your copy is older than its source",
            "  [WARN] old",
            "⚠ stale",
            "Deprecated: x",
            "WARN: y",
        ] {
            assert!(super::is_warning(l), "{l}");
        }
        for l in [
            "no warnings found",
            "started 3 containers",
            "warmed the cache",
        ] {
            assert!(!super::is_warning(l), "{l}");
        }
    }

    use super::*;

    const SAMPLE: &str = r#"{ "tools": [ {
        "id": "devenv", "name": "Dev environment", "marker": "devenv/project.env",
        "program": { "name": "devenv", "candidates": ["~/go/bin/devenv"], "version": ["version"],
                     "build": { "source": "../platform/devenv", "argv": ["go", "install", "./cmd/devenv"] } },
        "actions": [
          { "id": "check", "label": "Check setup", "role": "check", "argv": ["doctor"] },
          { "id": "logs-web", "label": "Follow web logs", "role": "logs", "argv": ["logs", "-f", "web"] },
          { "id": "up", "label": "Start", "role": "start", "argv": ["up"] },
          { "id": "down", "label": "Stop", "role": "stop", "argv": ["down"] }
        ] } ] }"#;

    #[test]
    fn a_config_parses_and_orders_its_actions() {
        let c = Config::parse(SAMPLE).unwrap();
        let t = c.tool("devenv").unwrap();
        let ids: Vec<&str> = ordered(&t.actions).iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["up", "down", "logs-web", "check"]);
        assert_eq!(Config::parse("{}").unwrap().tools.len(), 0);
    }

    #[test]
    fn actions_that_need_the_tool_running_wait_for_its_check() {
        let text = SAMPLE
            .replace(
                r#""argv": ["logs", "-f", "web"] }"#,
                r#""argv": ["logs", "-f", "web"], "when_running": true }"#,
            )
            .replace(r#""actions": ["#, r#""running": ["running"], "actions": ["#);
        let c = Config::parse(&text).unwrap();
        let t = c.tool("devenv").unwrap().clone();
        let root = Path::new("/w/kraft");
        let mut v = ToolsView {
            config: Some(Ok(c)),
            ..ToolsView::default()
        };
        v.roots.insert(
            "/w/kraft".into(),
            Some(("devenv".into(), root.to_path_buf())),
        );
        let logs = t.actions.iter().find(|a| a.id == "logs-web").unwrap();
        let up = t.actions.iter().find(|a| a.id == "up").unwrap();
        assert_eq!(v.tool_at(root).map(|t| t.id.as_str()), Some("devenv"));
        // Not known, then not running: hidden. Running: offered. Start is always offered.
        assert!(!v.offers(&t, logs, root) && v.offers(&t, up, root));
        v.up.insert(root.to_path_buf(), false);
        assert!(!v.offers(&t, logs, root));
        v.up.insert(root.to_path_buf(), true);
        assert!(v.offers(&t, logs, root));
        // A tool without a check offers everything.
        let mut plain = t.clone();
        plain.running.clear();
        v.up.clear();
        assert!(v.offers(&plain, logs, root));
        // The check is typed like any other command.
        assert!(Config::parse(&text.replace(r#"["running"]"#, "[\"run\\nning\"]")).is_err());
    }

    #[test]
    fn a_tool_may_name_its_mcp_server_and_app() {
        let with = |extra: &str| {
            Config::parse(&SAMPLE.replace(r#""actions": ["#, &format!("{extra} \"actions\": [")))
        };
        let c = with(r#""mcp": ["mcp", "--app"], "app": "ui://kiln/dashboard","#).unwrap();
        let t = c.tool("devenv").unwrap();
        assert_eq!(t.mcp, ["mcp", "--app"]);
        assert_eq!(t.dashboard(), Some("ui://kiln/dashboard"));
        // Older configs load as before; an app needs a server and a ui:// resource.
        assert_eq!(Config::parse(SAMPLE).unwrap().tools[0].dashboard(), None);
        assert!(with(r#""app": "ui://kiln/dashboard","#).is_err());
        assert!(with(r#""mcp": ["mcp"], "app": "https://example.com","#).is_err());
        assert!(with(r#""mcp": ["mc\np"],"#).is_err());
        // A summary tool needs the server, and a plain tool name.
        let app = r#""mcp": ["mcp"], "app": "ui://kiln/dashboard","#;
        let c = with(&format!(r#"{app} "summary": "status","#)).unwrap();
        assert_eq!(c.tool("devenv").unwrap().summary.as_deref(), Some("status"));
        assert!(with(r#""summary": "status","#).is_err());
        // The user allows a server from its dashboard: no dashboard, no summary.
        assert!(with(r#""mcp": ["mcp"], "summary": "status","#).is_err());
        assert!(with(&format!(r#"{app} "summary": "st atus","#)).is_err());
    }

    #[test]
    fn unsafe_configs_are_refused_without_echoing_them() {
        let bad = |from: &str, to: &str| Config::parse(&SAMPLE.replace(from, to)).unwrap_err();
        assert!(
            bad("\"marker\": \"devenv/project.env\"", "\"marker\": \"../x\"").contains("marker")
        );
        assert!(bad(
            "\"marker\": \"devenv/project.env\"",
            "\"marker\": \"/etc/x\""
        )
        .contains("marker"));
        assert!(bad("[\"doctor\"]", "[\"doctor\\nrm -rf ~\"]").contains("command"));
        assert!(bad("\"name\": \"devenv\"", "\"name\": \"dev env\"").contains("program"));
        let e = Config::parse("{ \"tools\": [ secret").unwrap_err();
        assert!(!e.contains("secret"), "{e}");
    }

    #[test]
    fn the_marker_is_found_above_a_folder_but_not_at_or_above_home() {
        let base = std::env::temp_dir().join(format!("talaria-tools-{}", std::process::id()));
        let home = base.join("home");
        let proj = home.join("code/client-a");
        std::fs::create_dir_all(proj.join("devenv")).unwrap();
        std::fs::create_dir_all(proj.join("web/src")).unwrap();
        std::fs::write(proj.join("devenv/project.env"), "").unwrap();
        let m = "devenv/project.env";
        assert_eq!(
            find_root(m, &proj.join("web/src"), &home),
            Some(proj.clone())
        );
        assert_eq!(find_root(m, &proj, &home), Some(proj.clone()));
        // A marker in the home folder itself, or outside it, is never used.
        std::fs::create_dir_all(home.join("devenv")).unwrap();
        std::fs::write(home.join("devenv/project.env"), "").unwrap();
        assert_eq!(find_root(m, &home.join("code"), &home), None);
        assert_eq!(find_root(m, &base, &home), None);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn commands_call_the_pinned_program_with_every_token_quoted() {
        let p = Path::new("/Users/demo/.local/bin/devenv");
        let line = command_line(p, &["logs".into(), "-f".into(), "it's".into()]).unwrap();
        assert_eq!(
            line,
            r#"'/Users/demo/.local/bin/devenv' 'logs' '-f' 'it'\''s'"#
        );
        assert_eq!(command_line(Path::new("devenv"), &[]), None, "never PATH");
        assert_eq!(command_line(p, &["a\nb".into()]), None);
    }

    #[test]
    fn a_rebuild_replaces_the_pinned_copy() {
        let c = Config::parse(SAMPLE).unwrap();
        let t = &c.tools[0];
        let (root, home) = (Path::new("/Users/demo/code/app"), Path::new("/Users/demo"));
        let pinned = Path::new("/Users/demo/go/bin/devenv");
        let line = rebuild_line(t, Some(pinned), root, home).unwrap();
        assert!(line.contains("GOBIN='/Users/demo/go/bin'"), "{line}");
        // A pin with another name, or none: the install folder.
        let other = rebuild_line(t, Some(Path::new("/Users/demo/bin/de")), root, home).unwrap();
        assert!(other.contains("GOBIN='/Users/demo/.local/bin'"), "{other}");
    }

    #[test]
    fn a_background_run_goes_through_direnv_when_the_root_has_an_envrc() {
        let base = std::env::temp_dir().join(format!("talaria-bg-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        let p = Path::new("/usr/local/bin/devenv");
        let d = Path::new("/opt/homebrew/bin/direnv");
        let plain = background_line(p, &["up".into()], &base, Some(d)).unwrap();
        assert!(!plain.contains("direnv") && plain.ends_with("'/usr/local/bin/devenv' 'up'"));
        std::fs::write(base.join(".envrc"), "").unwrap();
        let via = background_line(p, &["up".into()], &base, Some(d)).unwrap();
        assert!(via.contains("'/opt/homebrew/bin/direnv' exec"), "{via}");
        assert!(background_line(p, &["up".into()], &base, None)
            .unwrap()
            .starts_with("cd "));
        // A server replaces the shell, through direnv when the root has one.
        let server = server_line(p, &["mcp".into()], &base, Some(d)).unwrap();
        assert!(
            server.contains(" && exec '/opt/homebrew/bin/direnv' exec "),
            "{server}"
        );
        assert_eq!(server_line(p, &[], &base, Some(d)), None);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_build_runs_in_its_source_folder_into_the_install_folder() {
        let c = Config::parse(SAMPLE).unwrap();
        let b = c.tools[0].program.build.as_ref().unwrap();
        let home = Path::new("/Users/demo");
        let line = build_line(
            b,
            Path::new("/Users/demo/code/client-a"),
            &install_dir(&c.tools[0].program, home),
            home,
        )
        .unwrap();
        assert_eq!(
            line,
            "cd '/Users/demo/code/client-a/../platform/devenv' && mkdir -p '/Users/demo/.local/bin' && GOBIN='/Users/demo/.local/bin' 'go' 'install' './cmd/devenv'"
        );
        let paths = candidate_paths(&c.tools[0].program, home);
        assert_eq!(
            paths,
            [
                PathBuf::from("/Users/demo/go/bin/devenv"),
                PathBuf::from("/Users/demo/.local/bin/devenv")
            ]
        );
    }
}
