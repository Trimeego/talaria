//! SSH remotes: the same attach as local, with the command run over SSH and the WebSocket carried
//! through an SSH tunnel (TRD "SSH remotes", ADR 0009).
//!
//! Talaria drives the system `ssh` with a control connection it owns (`ControlMaster=auto`), so
//! `~/.ssh/config`, the agent and `known_hosts` all apply, and it never handles keys or passwords.
//! `BatchMode=yes`: a Mac app has no terminal for ssh to prompt in, so an interactive question
//! fails at once with a plain remedy instead of hanging. Nothing is installed on the remote.

use std::{
    hash::{Hash, Hasher},
    path::PathBuf,
    process::Stdio,
    sync::{Arc, Mutex},
    time::Duration,
};

use tokio::process::Command;

use crate::attach::{is_plain_profile_name, AttachError, AttachInfo, AttachMode, Attacher};

/// Hermes's install guide, for a host where `hermes` is not found.
pub const INSTALL_DOC: &str = "https://hermes-agent.nousresearch.com/docs/";

/// One remote machine, as the user configured it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SshHost {
    /// What the sidebar calls it.
    pub name: String,
    /// What `ssh` is given: an alias from `~/.ssh/config`, `host`, or `user@host`.
    pub alias: String,
    /// The `hermes` command on that machine, when it is not on the login shell's PATH.
    #[serde(default)]
    pub hermes: Option<String>,
    /// A `HERMES_HOME` on that machine, for a non-default home.
    #[serde(default)]
    pub hermes_home: Option<String>,
    /// Connect when Talaria starts.
    #[serde(default)]
    pub auto_connect: bool,
}

/// An ssh destination Talaria will pass on: letters, digits and `.-_@:`, not starting with `-`
/// (which ssh would read as an option).
pub fn is_plain_alias(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 255
        && !s.starts_with('-')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '@' | ':'))
}

/// A remote path Talaria puts in a shell command: letters, digits and `/._~-`, not starting with `-`.
pub fn is_plain_path(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 1024
        && !s.starts_with('-')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '~' | '-'))
}

impl SshHost {
    /// Why this host cannot be used as configured, in words for the settings screen.
    pub fn problem(&self) -> Option<&'static str> {
        if !is_plain_alias(&self.alias) {
            return Some("The SSH host may contain only letters, digits and . - _ @ :");
        }
        if self.hermes.as_deref().is_some_and(|h| !is_plain_path(h)) {
            return Some("The hermes path may contain only letters, digits and / . _ ~ -");
        }
        if self
            .hermes_home
            .as_deref()
            .is_some_and(|h| !is_plain_path(h))
        {
            return Some("HERMES_HOME may contain only letters, digits and / . _ ~ -");
        }
        None
    }
}

/// Runs `hermes gateway attach` on a remote machine and tunnels the WebSocket back.
#[derive(Clone)]
pub struct SshAttacher {
    pub host: SshHost,
    /// A named profile on that machine (`hermes -p NAME`); `None` is its default profile.
    pub profile: Option<String>,
    /// The `ssh` binary.
    pub ssh: PathBuf,
    /// Where the control sockets live (owner-only).
    pub control_dir: PathBuf,
    pub timeout: Duration,
    /// The forward this attacher opened last, closed before the next one.
    forward: Arc<Mutex<Option<String>>>,
}

impl std::fmt::Debug for SshAttacher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SshAttacher")
            .field("host", &self.host)
            .field("profile", &self.profile)
            .finish_non_exhaustive()
    }
}

impl SshAttacher {
    pub fn new(host: SshHost, control_dir: PathBuf) -> Self {
        Self {
            host,
            profile: None,
            ssh: PathBuf::from("/usr/bin/ssh"),
            control_dir,
            timeout: Duration::from_secs(30),
            forward: Arc::default(),
        }
    }

    /// A short, stable socket name per destination: a Unix socket path must stay under 104 bytes.
    fn control_path(&self) -> PathBuf {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.host.alias.hash(&mut h);
        self.control_dir.join(format!("cm-{:016x}", h.finish()))
    }

    fn base_args(&self) -> Vec<String> {
        let opt = |s: String| ["-o".to_owned(), s];
        [
            opt("ControlMaster=auto".into()),
            // Quoted: the path may hold spaces, and ssh splits an unquoted -o value at them.
            opt(format!("ControlPath=\"{}\"", self.control_path().display())),
            opt("ControlPersist=600".into()),
            opt("BatchMode=yes".into()),
            opt("ConnectTimeout=15".into()),
            opt("ServerAliveInterval=15".into()),
            opt("ServerAliveCountMax=3".into()),
        ]
        .concat()
    }

    /// The command the remote login shell runs. Every piece is validated plain text, so the
    /// single quotes need no escaping.
    fn remote_command(&self, mode: AttachMode) -> String {
        let flag = match mode {
            AttachMode::Start => "--start",
            AttachMode::Recover => "--recover",
        };
        self.remote_line(&format!(
            "gateway attach --json {flag} --timeout {}",
            self.timeout.as_secs()
        ))
    }

    /// `hermes [-p profile] <args>` in the remote login shell, with the host's HERMES_HOME.
    fn remote_line(&self, args: &str) -> String {
        let home = self
            .host
            .hermes_home
            .as_deref()
            .map(|h| format!("HERMES_HOME={h} "))
            .unwrap_or_default();
        let hermes = self.host.hermes.as_deref().unwrap_or("hermes");
        let profile = self
            .profile
            .as_deref()
            .map(|p| format!(" -p {p}"))
            .unwrap_or_default();
        format!("exec \"${{SHELL:-/bin/sh}}\" -lc '{home}{hermes}{profile} {args}'")
    }

    /// The program and arguments that run `hermes gateway tickets --serve` on the remote over this
    /// attacher's control connection (ADR 0014): REST then goes through the forwarded port.
    pub fn tickets_command(&self) -> (PathBuf, Vec<String>) {
        let mut a = self.base_args();
        a.extend([
            "--".into(),
            self.host.alias.clone(),
            self.remote_line("gateway tickets --serve"),
        ]);
        (self.ssh.clone(), a)
    }

    async fn ssh(
        &self,
        args: &[String],
        wait: Duration,
    ) -> Result<std::process::Output, AttachError> {
        let child = Command::new(&self.ssh)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .output();
        tokio::time::timeout(wait, child)
            .await
            .map_err(|_| {
                AttachError::Unreachable(format!("{} did not answer in time.", self.host.name))
            })?
            .map_err(|e| AttachError::Spawn(format!("ssh: {e}")))
    }

    fn control(&self, op: &str, forward: Option<&str>) -> Vec<String> {
        let mut a = self.base_args();
        a.extend(["-O".into(), op.into()]);
        if let Some(f) = forward {
            a.extend(["-L".into(), f.into()]);
        }
        a.extend(["--".into(), self.host.alias.clone()]);
        a
    }

    /// The remote user's home, as its login shell says it (for a path ssh must be given whole).
    pub async fn remote_home(&self) -> Result<String, AttachError> {
        let mut a = self.base_args();
        a.extend([
            "--".into(),
            self.host.alias.clone(),
            "printf %s \"$HOME\"".into(),
        ]);
        let out = self.ssh(&a, Duration::from_secs(20)).await?;
        if out.status.code() == Some(255) {
            return Err(classify_ssh_failure(
                &self.host.name,
                &self.host.alias,
                &String::from_utf8_lossy(&out.stderr),
            ));
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    }

    /// Forwards the local Unix socket `local` to the remote one at `remote` over the control
    /// connection (ADR 0020); a forward already open there is replaced.
    pub async fn forward_socket(&self, local: &str, remote: &str) -> Result<(), AttachError> {
        let spec = format!("{local}:{remote}");
        // A control connection outlives the app (ControlPersist): it may still hold this forward
        // from a run before, which would refuse a second one while its socket file is gone.
        let _ = self
            .ssh(&self.control("cancel", Some(&spec)), Duration::from_secs(5))
            .await;
        let _ = std::fs::remove_file(local);
        let out = self
            .ssh(
                &self.control("forward", Some(&spec)),
                Duration::from_secs(15),
            )
            .await?;
        if out.status.success() {
            return Ok(());
        }
        Err(AttachError::Unreachable(format!(
            "The connection to Talaria on {} could not be opened.",
            self.host.name
        )))
    }

    /// Closes a forward [`Self::forward_socket`] opened.
    pub async fn cancel_socket(&self, local: &str, remote: &str) {
        let spec = format!("{local}:{remote}");
        let _ = self
            .ssh(&self.control("cancel", Some(&spec)), Duration::from_secs(5))
            .await;
        let _ = std::fs::remove_file(local);
    }

    /// The control connection's directory, where this Mac's end of a forward lives.
    pub fn control_dir(&self) -> &std::path::Path {
        &self.control_dir
    }

    /// The SSH alias this attacher reaches.
    pub fn alias(&self) -> &str {
        &self.host.alias
    }

    /// The name the sidebar gives this remote.
    pub fn name(&self) -> &str {
        &self.host.name
    }

    /// Closes this attacher's tunnel and control connection (on remove, or quitting).
    pub async fn disconnect(&self) {
        let _ = self
            .ssh(&self.control("exit", None), Duration::from_secs(5))
            .await;
        *self.forward.lock().unwrap() = None;
    }
}

/// What a failed ssh run means, from ssh's own words on stderr (exit status 255).
/// A Unix socket path must fit in 104 bytes, and ssh first binds it with a 17-character temporary
/// suffix; a `"` would break the quoting in the ControlPath option.
pub fn control_path_problem(path: &std::path::Path) -> Option<String> {
    let s = path.to_string_lossy();
    if s.contains('"') {
        return Some("Talaria's SSH folder has a quote in its path; ssh cannot use it.".into());
    }
    if s.len() + 17 > 103 {
        return Some(format!(
            "Talaria's SSH control socket path is too long for macOS ({} bytes): {s}",
            s.len()
        ));
    }
    None
}

pub fn classify_ssh_failure(name: &str, alias: &str, stderr: &str) -> AttachError {
    let e = stderr.to_ascii_lowercase();
    let refused = |m: String| AttachError::Refused {
        message: m,
        exit_code: Some(255),
    };
    if e.contains("host key verification failed")
        || e.contains("remote host identification has changed")
    {
        return refused(format!(
            "{name}'s host key is not trusted yet. Connect once in Terminal with `ssh {alias}` to check and accept it, then Retry."
        ));
    }
    if e.contains("permission denied") || e.contains("too many authentication failures") {
        return refused(format!(
            "SSH sign-in to {name} failed. Talaria signs in without prompting: add your key to the SSH agent (`ssh-add`), or set it in ~/.ssh/config, then Retry."
        ));
    }
    // ssh refused its own options or config: retrying will not help.
    if e.contains("command-line line")
        || e.contains("bad configuration option")
        || e.contains("too long for unix domain socket")
    {
        let first = stderr.lines().next().unwrap_or("").trim();
        return refused(format!(
            "ssh refused Talaria's settings for {name}: {first}"
        ));
    }
    if e.contains("could not resolve hostname") {
        return refused(format!(
            "No machine called “{alias}” was found. Check the SSH host."
        ));
    }
    // Network trouble, sleep, a refused or timed-out connection: worth retrying by itself.
    AttachError::Unreachable(format!("{name} cannot be reached over SSH right now."))
}

/// `ws://HOST:PORT/PATH` → (host, port, path).
pub fn split_ws_url(url: &str) -> Option<(String, u16, String)> {
    let rest = url.strip_prefix("ws://")?;
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let (host, port) = if let Some(v6) = authority.strip_prefix('[') {
        let (h, p) = v6.split_once("]:")?;
        (h.to_owned(), p)
    } else {
        let (h, p) = authority.rsplit_once(':')?;
        (h.to_owned(), p)
    };
    Some((host, port.parse().ok()?, path.to_owned()))
}

fn free_local_port() -> std::io::Result<u16> {
    Ok(std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port())
}

impl Attacher for SshAttacher {
    async fn attach(&self, mode: AttachMode) -> Result<AttachInfo, AttachError> {
        if let Some(p) = self.host.problem() {
            return Err(AttachError::Refused {
                message: p.into(),
                exit_code: None,
            });
        }
        if self
            .profile
            .as_deref()
            .is_some_and(|p| !is_plain_profile_name(p))
        {
            return Err(AttachError::Refused {
                message: "That profile name is not valid.".into(),
                exit_code: None,
            });
        }
        let dir = &self.control_dir;
        if let Some(p) = control_path_problem(&self.control_path()) {
            return Err(AttachError::Refused {
                message: p,
                exit_code: None,
            });
        }
        std::fs::create_dir_all(dir).map_err(|e| AttachError::Spawn(e.to_string()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
        }
        let name = self.host.name.clone();
        let mut args = self.base_args();
        args.extend([
            "--".into(),
            self.host.alias.clone(),
            self.remote_command(mode),
        ]);
        let out = self
            .ssh(&args, self.timeout + Duration::from_secs(20))
            .await?;
        let stdout = String::from_utf8_lossy(&out.stdout);
        match out.status.code() {
            // ssh itself failed: its stderr says why. Never shown raw.
            Some(255) => {
                return Err(classify_ssh_failure(
                    &name,
                    &self.host.alias,
                    &String::from_utf8_lossy(&out.stderr),
                ))
            }
            Some(127) if stdout.trim().is_empty() => {
                return Err(AttachError::Refused {
                    message: format!(
                        "Hermes was not found on {name}. Install it there ({INSTALL_DOC}), or set this host's hermes path."
                    ),
                    exit_code: Some(127),
                })
            }
            None => return Err(AttachError::Unreachable(format!("The SSH connection to {name} was cut."))),
            _ => {}
        }
        let info = AttachInfo::parse(&stdout, out.status.code())?;
        let (rhost, rport, path) = split_ws_url(info.url()).ok_or_else(|| {
            AttachError::Unreadable("the gateway URL is not ws://host:port".into())
        })?;
        // The previous tunnel (if any) points at an old port; a recovered owner may have moved.
        let old = self.forward.lock().unwrap().take();
        if let Some(old) = old {
            let _ = self
                .ssh(&self.control("cancel", Some(&old)), Duration::from_secs(5))
                .await;
        }
        let local = free_local_port().map_err(|e| AttachError::Spawn(e.to_string()))?;
        let spec = format!("127.0.0.1:{local}:{rhost}:{rport}");
        let fwd = self
            .ssh(
                &self.control("forward", Some(&spec)),
                Duration::from_secs(15),
            )
            .await?;
        if !fwd.status.success() {
            return Err(AttachError::Unreachable(format!(
                "The tunnel to {name}'s gateway could not be opened."
            )));
        }
        *self.forward.lock().unwrap() = Some(spec);
        Ok(info.with_url(format!("ws://127.0.0.1:{local}{path}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_paths_that_ssh_cannot_use_are_refused_up_front() {
        use std::path::Path;
        assert!(control_path_problem(Path::new(
            "/var/folders/ab/T/talaria-ssh/cm-0123456789abcdef"
        ))
        .is_none());
        let long = format!(
            "/Users/{}/Library/Application Support/Talaria/ssh/cm-0123456789abcdef",
            "u".repeat(20)
        );
        assert!(control_path_problem(Path::new(&long))
            .unwrap()
            .contains("too long"));
        assert!(control_path_problem(Path::new("/tmp/a\"b/cm-x")).is_some());
    }

    #[test]
    fn ssh_refusing_its_options_stops_instead_of_retrying() {
        let e = classify_ssh_failure(
            "Lab box",
            "lab",
            "command-line line 0: keyword controlpath extra arguments at end of line\n",
        );
        assert!(matches!(e, AttachError::Refused { .. }), "{e:?}");
        assert!(e.to_string().contains("ssh refused"));
    }

    fn host() -> SshHost {
        SshHost {
            name: "Lab box".into(),
            alias: "lab".into(),
            hermes: None,
            hermes_home: None,
            auto_connect: false,
        }
    }

    #[test]
    fn the_remote_command_runs_hermes_in_the_login_shell() {
        let mut a = SshAttacher::new(host(), "/tmp/t".into());
        assert_eq!(
            a.remote_command(AttachMode::Start),
            "exec \"${SHELL:-/bin/sh}\" -lc 'hermes gateway attach --json --start --timeout 30'"
        );
        a.host.hermes = Some("~/.local/bin/hermes".into());
        a.host.hermes_home = Some("/srv/hermes-home".into());
        a.profile = Some("work".into());
        assert_eq!(
            a.remote_command(AttachMode::Recover),
            "exec \"${SHELL:-/bin/sh}\" -lc 'HERMES_HOME=/srv/hermes-home ~/.local/bin/hermes -p work gateway attach --json --recover --timeout 30'"
        );
        let args = a.base_args();
        assert!(args.contains(&"BatchMode=yes".to_owned()));
        assert!(args
            .iter()
            .any(|x| x.starts_with("ControlPath=\"/tmp/t/cm-")));
    }

    #[test]
    fn anything_that_could_reach_a_shell_or_ssh_options_is_refused() {
        for bad in ["-oProxyCommand=x", "a b", "a;b", "$(x)", "a'b", ""] {
            assert!(!is_plain_alias(bad), "{bad}");
        }
        for ok in [
            "lab",
            "me@lab.example.com",
            "buildbox",
            "10.0.0.2",
            "fe80::1",
        ] {
            assert!(is_plain_alias(ok), "{ok}");
        }
        for bad in ["/x y", "a'b", "$HOME/x", "`x`", "-x"] {
            assert!(!is_plain_path(bad), "{bad}");
        }
        let mut h = host();
        h.hermes = Some("/bin/hermes; rm -rf ~".into());
        assert!(h.problem().is_some());
    }

    #[test]
    fn ssh_failures_read_as_plain_states() {
        let c = |s: &str| classify_ssh_failure("Lab box", "lab", s);
        assert!(
            matches!(c("Host key verification failed."), AttachError::Refused { message, .. } if message.contains("ssh lab"))
        );
        assert!(
            matches!(c("me@lab: Permission denied (publickey)."), AttachError::Refused { message, .. } if message.contains("ssh-add"))
        );
        assert!(matches!(
            c("ssh: connect to host lab port 22: Operation timed out"),
            AttachError::Unreachable(_)
        ));
        assert!(matches!(
            c("ssh: connect to host lab port 22: Connection refused"),
            AttachError::Unreachable(_)
        ));
        assert!(matches!(
            c("ssh: Could not resolve hostname nope"),
            AttachError::Refused { .. }
        ));
    }

    #[test]
    fn gateway_urls_split_into_host_port_and_path() {
        assert_eq!(
            split_ws_url("ws://127.0.0.1:8765/api/ws"),
            Some(("127.0.0.1".into(), 8765, "/api/ws".into()))
        );
        assert_eq!(
            split_ws_url("ws://[::1]:9/api/ws"),
            Some(("::1".into(), 9, "/api/ws".into()))
        );
        assert_eq!(split_ws_url("wss://x:1/"), None);
        assert_eq!(split_ws_url("ws://nohost/"), None);
    }
}
