# 0014: Hermes's dashboard REST API for management screens

Status: accepted (2026-12-03). Supersedes ADR 0013.

## Context

Talaria reached Hermes only through the gateway WebSocket. Where the gateway fell short it used Hermes's
command line (ADR 0013: `hermes cron edit|run`, this Mac only) or typed Hermes's own setup into a terminal.
The gateway's `cron.manage` shows only the first 100 characters of a prompt, and cannot set a model or folder,
change a task or run it now.

The same listener that serves `/api/ws` also serves Hermes's dashboard API (`gateway/run_api.py`; about 360
routes in v0.23.5). Native clients authenticate there with a single-use `native-http` ticket from
`hermes [-p <profile>] gateway tickets --serve`, sent as `x-hermes-gateway-ticket`. That command is a
long-lived process that answers one JSON line per request after a hello line. It never starts a gateway, and
it runs over ssh as well as locally.

## Decision

- **Conversations stay on the WebSocket** (generation-fenced, replayed, approvals). **Management screens
  and dashboards use REST.**
- `talaria_gateway::rest`:
  - One ticket process per connection: local `hermes`, or the remote's over the connection's ssh control
    socket (`SshAttacher::tickets_command`).
  - Requests go only to the loopback origin of the WebSocket Talaria dialed, which for a remote is the
    forwarded port. The client is rebuilt from the current URL on each call, because the port changes with
    every reconnect.
  - Tickets are scoped to a profile. A request naming no profile, `all`, or another profile gets
    `403 profile_scope_mismatch`, so `Rest` adds `profile=<name>` to every request itself.
  - A 401 means nothing ran: retry once with a fresh ticket process.
  - Error text comes from `detail`. For 422 only its `msg`s are used, because the validation `input` echoes
    what was sent.
  - Tickets and response bodies are never logged.
- **Scheduled tasks move entirely to REST:**
  - Tasks are listed with their whole prompts (`GET /api/cron/jobs`).
  - Create is one `POST` carrying model and folder.
  - Edit is a `PUT` with `updates`. An empty string clears the model, provider or folder.
  - Pause, resume and remove go through their own routes.
  - Run now is `trigger`, which holds the request until the run ends (up to four hours here; a longer run
    carries on in Hermes). The row shows it running until then, and also whenever the list reports a
    `live_execution` (a run started elsewhere). A running task offers Stop (`cancel`), which ends the run and
    the waiting `trigger`.
  - This works for SSH remotes too.
  - `hermes_cli` keeps only `locate`. The command-line path, the add-then-edit step and the prompt-preview
    guard are gone.
- **The API is unversioned.**
  - `contracts/hermes-<version>/dashboard-openapi.json` keeps the route list of the Hermes that Talaria targets.
  - `rest::ROUTES` names every route Talaria uses, with its method. `missing_routes` checks that list against
    the saved route list (a unit test) and against a running Hermes's `/openapi.json` (the live test).
  - Add a route to `ROUTES` before using it.
  - A route a Hermes lacks gets a plain message, with no command-line fallback (decided with the user).

## Consequences

- Scheduled tasks gain whole prompts, a model and folder at creation, edits, Run now and Stop on every
  profile, local or remote.
- The next moves onto REST, chosen by the user: provider sign-in (`/api/providers/oauth/*`), custom
  endpoints, adding MCP servers, and full-text session search. They are listed in `docs/backlog.md`.
- A Hermes update can change REST behaviour without a contract diff. The route check catches removed
  routes, not changed shapes, so answers are parsed leniently into Talaria's own types
  (`cron_tasks::Task`).

## Amendment (2026-12-03): the four terminal flows

- **Provider sign-in.** `GET /api/providers/oauth` names each provider's flow. A `device_code` provider signs
  in inside Talaria, on any profile: `POST …/{id}/start` gives a code and an `https://` page (Open page, Copy
  code), then `GET …/poll/{session}?wait=20` long-polls until it is approved, fails or expires; Cancel sends
  `DELETE …/sessions/{session}`. `external` providers (Hermes refuses to run them itself) keep Hermes's own
  command in a terminal, this Mac only. The code is never logged (`manage::SignIn` Debug leaves it out).
- **Custom endpoints.** Listed, added, changed, checked (`validate`, which offers the endpoint's models to
  pick), made the default (`activate`) and removed over REST, on any profile, in a slide-in form
  (`root/endpoint_sheet.rs`, `talaria_core::custom_endpoints`). Making it the default is the user's
  explicit choice, so the old silent default change from `hermes model` is gone for endpoints. A key is sent
  only when typed (empty keeps the saved one) and never comes back from Hermes.
- **MCP servers from the catalog.** `GET /api/mcp/catalog` lists Hermes's approved servers under the MCP
  screen; Add… shows what each runs (command and arguments, or address, and any repository it builds) and a
  masked field per setting before `POST /api/mcp/catalog/install`. Hand-written servers still need
  `hermes mcp add`.
- **Full-text search.** The sidebar search, once typing pauses (250 ms), asks `session.list` for titles and
  `GET /api/sessions/search` (scheduled runs excluded) for messages; conversations found only by what was
  said in them show under "In conversations" with the matching snippet. Snippets are shown, never logged.
  Typed text is percent-encoded (`rest::query_value`), so it can never add a parameter.
- The live test now checks `ROUTES` against the running Hermes's `/openapi.json` (it did not before) and
  exercises each flow it can without a real account.

## Amendment: usage and cost (2026-12-03)

- **A profile's usage** is a management screen (`Panel::Usage`, any profile): `GET /api/analytics/usage?days=N`
  for totals, days, Hermes's background tasks and tools, and `GET /api/analytics/models?days=N` for each model
  with its provider, fetched together and joined in `talaria_core::usage`. Periods are 7, 30 or 90 days, as in
  Hermes Desktop (30 by default); an answer for a period no longer chosen is dropped. Cost is the actual
  figure when a provider reported one, else Hermes's estimate, and the screen says which. Missing days are
  drawn as empty bars. Model rows Hermes splits by provider with nothing on one side are dropped.
- **A session's usage** shows in its header ("54.6k tokens · $0.31 · context 34%", detail in a tooltip). The
  contract lists a `session.usage` method, but the shared gateway refuses it ("not available on this Hermes
  backend"), so the figures come from two places: the stored record (`GET /api/sessions/{id}`: tokens, model
  calls, estimated and actual cost), read when the session opens and after each reply, and the live `usage`
  object on `session.usage` and `message.complete` events (context, cache hits, compressions, and counters
  running ahead mid-turn). Only those numbers are kept from the record; its text fields are never kept or
  logged.
