# 0003. Submit retries reuse the `input_id`; prompts are events

Status: accepted, 2026-12-01

## Context

The TRD says: `prompt.submit` carries a client `request_id`; on an uncertain ACK, query `prompt.receipt` before
resubmitting; never send a turn twice. Reading Hermes v0.23.5 (`gateway/session_authority.py`,
`gateway/session_controls.py`) shows two facts the TRD did not have:

1. The canonical submit identity is `input_id` (the legacy `submission_id` is translated to it). The authority
   admits by (principal, session, `input_id`) and returns the existing admission when it already has one
   (`admissions.admit(...)` returns `(row, created)`; the payload digest must match).
2. `prompt.receipt` is keyed by `admission_id`, which only exists in the ACK. After a lost ACK there is no
   `admission_id` to ask about.

Separately, canonical gateways deliver approvals and clarifies as events (`approval.request`,
`clarify.request`, and their `.settled` twins) and pending ones also appear in `session.resume`'s
`prompts`. They are answered with `approval.respond` / `clarify.respond`, not as JSON-RPC server requests.

## Decisions

- **One `input_id` per user intent, generated once.** A retry resends the identical params, including the same
  `input_id` and text. Resubmitting is safe because the gateway deduplicates by that identity, so "never send a
  turn twice" holds at the turn level even when the frame is sent twice.
- **`prompt.receipt` is used when an `admission_id` is known** (an ACK with `unknown` status, or a receipt for a
  queued admission), not as a precondition for retry.
- **Outcomes are three-way:** `Admitted`, `Refused` (the gateway answered with an error; definite, not retried)
  and `Uncertain` (connection lost or timed out; retried with the same `input_id`). A `permission_denied`
  refusal right after a reconnect is retried briefly, because the supervisor has not yet re-resumed the session
  on the new connection.
- **Prompts are modelled once** as `PendingPrompt` with a `PromptRef { session_id, prompt_id, execution_generation }`,
  built from events or from snapshot `prompts`. Responses take a `PromptRef`, so an answer always names the exact
  prompt and generation shown, never "the latest".
- Genuine server requests (`sudo`, `secret`, `vault.*`, `preview.*` and so on) keep the exactly-once path in `rpc.rs`.

## Consequences

- The core crate persists the `input_id` with the draft so a force-quit and relaunch retries the same intent.
- If upstream ever stops deduplicating by `input_id`, retries could duplicate turns; the supervisor tests pin the
  retry behaviour, and the integration job against a real gateway should cover it.
