# 0004: A profile is its own gateway; Talaria holds one connection per profile

Status: accepted (M2). The TRD asks for "list, switch (live swap), per-profile session lists" and leaves the mechanism open.

## What a real gateway does

Probed against Hermes v0.23.5 in a throwaway `HERMES_HOME` with two profiles (`default`, `work`):

- `profiles.list` returns every profile (name, path, model, provider, `is_default`), whichever gateway is asked.
- Each profile has its own gateway owner. `hermes -p <name> gateway attach` yields that profile's URL and ticket.
- Every method takes an optional `profile`. Naming a profile other than the one the gateway serves is refused
  with `profile_mismatch` (seen for `session.create` and `session.list`). So the gateway never mixes profiles; the
  risk is only a client sending to the wrong connection.

## Decision

- One `Supervisor` (attach, dial, replay) per profile, created the first time the profile is used and kept while
  the app runs, so a profile that needs input stays visible while another is on screen. Switching is a change of the
  active profile, not a reconnect.
- State is per profile: `AppState` (sessions, list cache, open sessions, drafts) is parked, not cleared, on switch.
- Every user action is stamped with the profile of the state it was dispatched from, and the backend routes it by
  that stamp. An action cannot follow the user to another profile after a switch.
- Every update from a connection is applied to that connection's profile state, never to "whatever is active".
- Every request also carries `profile`, so a routing mistake fails as `profile_mismatch` instead of acting.
- Persisted unsent messages record their profile (old records default to `default`) and are resent only through that
  profile's connection.
- Keys are `(connection, profile)` from the start. `connection` is always `local` until M3, so SSH hosts add no
  second refactor, and the status socket's records use the same pair.

## Consequences

- More than one gateway may be started on a machine (each is a normal `hermes gateway` owner for its profile).
- The profile list comes from any connected gateway; the default profile's is used first.
