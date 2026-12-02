# 0005: Quick entry on ⌘⇧Space, and notifications that never show the prompt's text

Status: accepted (M2). The TRD asks for a global quick-entry hotkey and for notifications about prompts when the
window is not focused. It names no key and does not say what a notification may contain.

## Hotkey

- **⌘⇧Space**, registered with Carbon's `RegisterEventHotKey`. That call needs no Accessibility permission (an
  event tap would), and the app only ever receives this one combination.
- Upstream's Electron desktop app uses the same default (`CommandOrControl+Shift+Space` in
  `apps/desktop/electron/quick-entry.ts`), so people moving between the two keep one habit.
- First try was ⌃⌥Space. macOS ships that as "Select next source in Input menu"; it is off on this Mac but on by
  default for anyone with two input sources, so it was dropped.
- If another app holds the combination, registration fails, a warning is printed, and the menu-bar item's "Quick
  Entry…" still opens the panel. A setting to change the key is later work.

## Notification and menu-bar text

- A notification says which kind of prompt ("Approval needed", "Hermes has a question") and the session title,
  with "Open Talaria to answer." as the body. It never includes the command waiting for approval or the question.
- The menu-bar menu lists sessions by title only.
- Why: a command can contain a token, a password or a private path. Notifications show on the lock screen and stay
  in Notification Center; the menu bar shows during screen sharing. This is the rule the status socket already
  follows (no transcript text leaves the window). macOS's "Show previews: when unlocked" setting was not relied on,
  since it is per user and off for many.
- When more than two new prompts arrive at once (a launch or a reconnect replaying what was already pending), one
  summary notification replaces the flood.

## One Talaria at a time

The TRD gives the app a single-instance lock. The status socket is that lock: at start, if
`status.sock` accepts a connection, another Talaria is running, so the new process asks macOS to bring
`dev.trimeego.talaria` forward and exits. Demo mode (`TALARIA_DEMO`) skips the check so screenshots can run beside
a real instance. Without it, a second launch added a second menu-bar item, badge and set of notifications, and
could not take the hotkey.
