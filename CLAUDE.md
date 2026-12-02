# Talaria

Native Rust (gpui) macOS client for Hermes Agent. Requirements: the Talaria TRD (claude.ai doc
`9NSqZm2kFkmmWudVDedMGP`). Reference only, never copied: `../hermes-agent-ref` (Hermes v0.23.5).

## Commands

- `cargo xtask codegen` regenerates `talaria-protocol` from `contracts/hermes-<version>/`; `--check` fails on drift.
- `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`.
- `cargo xtask bundle [--debug]` builds an ad-hoc signed `target/bundle/Talaria.app`. `cargo xtask bundle --notarize` (release only) signs it with the Developer ID certificate in the login keychain (hardened runtime, `xtask/resources/Talaria.entitlements`), notarizes it with the notarytool keychain profile `talaria-notary`, staples it, checks it with `spctl` and writes `target/bundle/Talaria-<version>.zip`; `--sign` stops before notarizing. The identity is used by hash: its name holds the developer's legal name and team ID, which never go in the repo or output.
- Live test against a real gateway in a throwaway home (needs hermes + python3; first run `HERMES_HOME=<tmp> hermes pm repair`): `TALARIA_TEST_HERMES_HOME=<tmp> cargo test -p talaria-gateway --test live_stub -- --ignored`. It captures real frames into `tests/fixtures/live/`.

## Toolchain

- libghostty-vt (embedded terminals) builds from Ghostty's source with Zig 0.17 (`brew install zig`); the first build fetches Ghostty (about two minutes).
- gpui needs Xcode's Metal compiler. `.cargo/config.toml` sets `DEVELOPER_DIR` to /Applications/Xcode.app, so no `sudo xcode-select` is needed for cargo builds. If shaders fail to compile, run `xcodebuild -downloadComponent MetalToolchain`.
- Never print or log an attach result's `ticket` or `protocols`: the ticket is also inside `hermes-gateway-ticket.<ticket>`.

## Public repository

https://github.com/Trimeego/talaria is public. Before every push, check the outgoing commits for tickets, keys, tokens,
real home paths, personal email, and real host or user names (SSH hosts from `~/.ssh/config` included;
demo and test data use made-up names such as lab, gpu, buildbox). Signing material (Developer ID, notarytool profile, Sparkle EdDSA private key)
lives in the login keychain or GitHub Actions secrets, never in files; the repo holds only the Sparkle public key.
Live fixtures come from a throwaway `HERMES_HOME`: look at them before committing. Commit as the GitHub noreply address.

## Crate rules

- SSH remotes (`talaria_gateway::ssh`, `talaria_core::machines`, ADR 0009): a remote connection's key is `<profile>@<ssh alias>` (profile names never contain `@`); everything keyed by profile (states, drafts, status, actions) takes it as is. ssh runs with `BatchMode=yes` and a Talaria-owned `ControlPath`; every alias, path and profile is checked against a plain character set before it reaches ssh or a shell. Remotes are saved in `remotes.json` beside the state file. `TALARIA_SSH=<path>` swaps the ssh binary; `scripts/fake_ssh.py` stands in for a remote (it runs the command here and does the forward itself), but it skips real ssh's parsing: check SSH changes with the real client too, e.g. a throwaway `/usr/sbin/sshd -f <cfg>` on 127.0.0.1 and a wrapper running `/usr/bin/ssh -F <cfg>` (OpenSSH 10 keeps each connection in an `sshd-session` process that outlives the listener). Control sockets live in `$TMPDIR/talaria-ssh`. The app logs to `~/Library/Logs/Talaria/talaria.log` (0600; `RUST_LOG` sets the level); never log tickets, prompts or transcript text.

- Control socket (`talaria_status::control`, `control.sock`, 0600, peer uid checked): one JSON request and reply per connection for `talaria open|send|sessions`; requests are validated before the app sees them, and the app answers on the UI thread (`talaria-app/src/control.rs`). `Action::SendExternal` opens a session only if its view is not `resumed`, since re-resuming rebuilds the transcript. To drive the real app without touching the user's state: `HOME=<tmp> HERMES_HOME=<tmp hermes home> target/debug/talaria`, then the CLI with the same `HOME`.
- `talaria-status`: Rex terminals are published under `TERMINALS` (`"rex:terminals"`: a colon is never in a profile name, so it cannot collide) and tagged `kind: "terminal"`; the field is left out for sessions so existing readers see no change.
- `talaria-status`: the status socket (`~/Library/Application Support/Talaria/status.sock`, 0600, read-only, no transcript text) and the `talaria status` client. gpui-free. The app binary runs CLI subcommands before starting the window.
- Model/reasoning picks go through `session.mutate` (`Mutation::Model`/`Reasoning`), fenced on revision AND `execution_generation`; a mid-turn pick returns `status: deferred`. A real gateway reports an unpinned reasoning effort as `""`, not null.
- Slash commands follow the gateway contract (`talaria_gateway::slash`): `slash.exec` first, `command.dispatch` as the fallback. Completion items are slash-less (`text:"model"`, `display:"/model"`) and `replace_from` is a character column. Never render a skill/send directive's `message`; show its `display`. A fresh snapshot rebuilds the transcript, so add a notice after re-reading the session, not before.
- A user message's gateway row id (`row_id`, kept as `Row::User.message_id`) is what branch (`through_message_id`) and rewind (`target_message_id`) name. A rewind receipt's `target_message.content` is the text to put back in the composer; a branch receipt's `branched_session_id` is the new session. Both are generation-fenced, and a rewind bumps the generation.
- macOS surfaces live in `talaria-app/src/macos.rs` (objc2): Dock badge, `UNUserNotificationCenter` (only when `NSBundle.mainBundle` has a bundle id; a bare `cargo run` binary would crash asking), the menu-bar item, and the Carbon quick-entry hotkey (⌘⇧Space, ADR 0005). Notifications and the menu name the session and kind of prompt only, never the command or question (they show on the lock screen and in screen shares). A second launch finds the status socket answering, activates the first and exits. Clicks come back as `MacEvent`s over a channel. What to count or notify is `talaria_core::attention` (gpui-free, tested).
- Projects (ADR 0010, `talaria_core::projects`, `root/sidebar_view.rs`): Hermes's own per-profile projects. `projects.tree` (with `preview_limit`) for the overview, `projects.project_sessions` takes `project_id` (not `id`); both are parsed leniently from raw JSON. Hermes may list one folder twice (`/var/…` and `/private/var/…`); follow Desktop's filter (folder groups only with sessions). Project icons are codicon names drawn as Lucide SVGs (`talaria-ui/src/icons.rs`, bundled via `Assets`); colours are CSS strings (`parse_color`). A project's ⋯ menu offers "Open in <editor>" only for editors found installed (`talaria_core::code_editors`: /Applications, ~/Applications, Setapp) and only for a profile on this Mac. Model icons (`talaria_core::model_icons`, Settings → Model icons…, `Panel::ModelIcons`): the user's icon per model family or model, saved in `Persisted.model_icons` (not `ViewPrefs`, which is `Copy`); a recognised family shows its maker's logo until the user picks another or `NO_ICON`; the open session's live model wins over the list's; makers' logos are Lobe Icons' mono SVGs (`assets/icons/logo-*.svg`, MIT, `LICENSE-lobe-icons`); `TALARIA_DEMO=model-icons` with `TALARIA_DEMO_PICK=f:<family>` shows the screen with a picker open. The window draws its own title bar (`TitlebarOptions { appears_transparent }`); `TALARIA_DEMO=projects|project` and `TALARIA_DEMO_MENU=layout|settings` show the new chrome for screenshots; Branch lanes (`talaria_core::worktree`): Talaria runs git itself (no prompt, no stdin, fixed PATH; nothing forced) to add a worktree beside the repo (`<repo>-<branch>`); Hermes labels a worktree lane with its folder name, lists it only once a session there has a message, and ignores a worktree outside the project's folders unless it is attached with `projects.add_folder` (the user accepted the extra folders; removing the lane detaches it). Talaria shows lanes it made until Hermes lists them (`Root::new_lanes`); `TALARIA_DEMO_LANE=1|pending` with `TALARIA_DEMO=project`. Themes (`talaria-ui/src/theme.rs`): `THEME` derefs to the `DARK` or `LIGHT` palette (an atomic set each frame by `Root::apply_appearance` from `ViewPrefs.appearance` and the window's appearance); colours, syntax included, come only from `THEME`; `TALARIA_APPEARANCE=light|dark` forces one for screenshots. A `TALARIA_DEMO` window is a non-activating panel above other windows that never takes focus (a hidden gpui window stops drawing; a focused one takes the user's typing). `TALARIA_DEMO=clarify` shows a question with long choices (one per line); `TALARIA_DEMO=splash|about` shows the splash or About card (`root/splash_view.rs`; the splash waits on `AppState::loading_step`, at most 12 s, once per launch); `TALARIA_DEMO_TOP=<px>` holds the transcript that far from its top (synthetic scroll and click events do not reach the window).
- Rex terminals (ADR 0010, `talaria-rex`, `talaria_core::terminals`): the `rex` CLI with `--json`; every read passes `--autostart=false`; block calls need `-s <session>`. A record's `msg` (and an OSC 7501 `msg` is base64) is shown only in the project list: `Record`/`Status` Debug redact it, raw event lines are never logged, and it never goes to notifications, the menu or the status socket. `cargo run -p talaria-rex --example rex_list` prints what Talaria sees; `cargo test -p talaria-rex --test live_rex -- --ignored` works in a throwaway session it kills. Never `rex kill` any other session. Rex `pwd` answers carry this Mac's name (`file://<name>.local/…`): tests use made-up hosts.
- Talaria's own terminals (ADR 0011, `talaria-terminal`, `talaria-ui/src/terminal_view.rs`): `talaria terminal-host` (dispatched before the one-Talaria check) owns the PTYs and outlives the app; the app starts it with `client::ensure_host` and serves nothing itself. `terminals-v1.sock` is 0600 with a peer uid check; bump `wire::VERSION` (and so the socket name) only for a break, since an old host meets a new app after an update. Only the host's libghostty answers the program (never register `on_pty_write` in the app); never panic in an effect callback (it aborts the host and every terminal); never log terminal bytes, titles or status messages, never write scrollback to disk. In the app they are `talaria_rex::Terminal`s with ids prefixed `talaria:`. `cargo test -p talaria-terminal` runs a real login shell on a throwaway socket. To look at one in the real app: `HOME=<short tmp> target/debug/examples/open_terminal target/debug/talaria /tmp/kraft "<command>"`, then `HOME=<same> TALARIA_DEMO=projects TALARIA_SHOW_TERMINAL=1 target/debug/talaria` (keep the home short: the socket path must fit in 103 bytes; `cargo` itself cannot run under a fake HOME).
- Management screens (`talaria_core::manage`, `root/manage_view.rs`): `cron.manage` addresses a job by its `job_id` passed as `name`; a bad schedule comes back as `{success:false, error:<Hermes's list of valid forms>}`. `tools.configure` without a session persists to the profile and applies to new sessions. `skills.reload` is refused (4001) without a `session_id`. `skills.manage inspect` resolves hub identifiers only, not installed skills. There are no `inbox.*` methods in v0.23.5: the Inbox is the session list's `source:"cron"` rows, with a per-profile "seen" time.
- `talaria-protocol`: generated types and method tables. No I/O. Never hand-edit `src/generated/`.
- `talaria-gateway` is the only crate that talks to Hermes. `talaria-core` is gpui-free and must compile and test without gpui.
- UI views read core state and dispatch actions; they never call the gateway.
- gpui layout: a `div()` is display Block by default, and a Block parent mis-sizes wrapping content (a text field shrinks to its placeholder; a wrapped paragraph gets one line of height and overlaps what follows). Give any parent of text fields or wrapping text `.flex().flex_col()`, and a `max_w(..)` column `.w_full()` too. A `w_full().max_w(..)` column inside a scroll container has its text measured at the unclamped width, so a wide window makes the scroll content too short (the last lines hide): the transcript's reading column takes an exact width from the scroll handle's bounds of the last frame (`Root::col_w`). A flex item will not shrink below its content without `.min_w_0()` (a long code line pushed the main pane past a narrow window). Check layouts with a screenshot: `TALARIA_DEMO=<mode>`, `TALARIA_WINDOW=<w>x<h>` for other sizes, and `screencapture -l <window id>` with the window found by the debug build's PID (an installed Talaria may be running too).
- Never read or write `~/.hermes`. Never install or repair Hermes.

## Correctness rules

- Answer every server request exactly once, by `srq-<n>` id. Approval/clarify answers name the exact `prompt_id` and generation. Drop a request's UI on `request.cancel`.
- One `input_id` per user intent, generated once. After an uncertain ACK resend the identical `prompt.submit` (same `input_id`): the gateway dedupes by it (ADR 0003). Use `prompt.receipt` only when an `admission_id` is known.
- Canonical approvals and clarifies are events (`approval.request`, `clarify.request`), answered by `approval.respond` / `clarify.respond` with a `PromptRef` (session, prompt_id, generation).
- Reconnect: `attach --recover`, re-dial, `session.resume`, `session.events.since`; re-render open prompts from replay.
- Merge refreshes over local state; reject out-of-order responses with generation counters.
- Keep durable session id, runtime id and lineage root distinct.
- Metadata edits use `session.mutate` with an expected revision; on conflict re-snapshot.
- Tickets are secrets: memory only, never logged, a fresh one per dial.

## Backlog

`docs/backlog.md` lists enhancements the user wants mixed in with other work and bug fixes. Add requests there as they come up, check it when choosing what to do next, and move items to Done with their commit.

## Decisions

ADRs live in `docs/decisions/`. Write one for every choice the TRD leaves open.

## UI principles

From the usability review of a856b34 (standing unless the user says otherwise). Keep: no default on approvals,
plain-word delivery states, drafts per session, scroll-follow only at the bottom, views only dispatch `Action`s.
Do: selectable/copyable transcript and code blocks (never clip); native Mac behavior (menu bar, ⌘Q/⌘W/⌘N/⌘,,
selection/undo/word-jump/IME in text fields); sidebar shows Needs input / Failed / Running distinctly; one meaning per
colour (accent is not for everything); legible tool rows (args, output, duration, failed, expandable) and kept
reasoning; show model and cwd, folder choice on New, Rename UI; row actions take no layout space, destructive
confirms expire, Archive undoable with a view; prompts can't be scrolled out of sight and show their ⌘ labels;
cap reading width and make connection state visible.
