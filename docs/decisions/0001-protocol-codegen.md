# 0001. Protocol codegen from the pinned OpenRPC contract

Status: accepted, 2026-12-01

## Context

The TRD binds `talaria-protocol` to `gateway-contract.openrpc.json` at a pinned Hermes version (v0.23.5).
The contract has 265 legacy methods, 54 canonical methods (`x-canonical-methods`), 16 server requests,
80 events and 917 schemas under `components.schemas`.

## Decisions

- **Generator: typify 0.10** run from `cargo xtask codegen`, output committed under
  `crates/talaria-protocol/src/generated/`. `--check` regenerates in memory and fails on any difference.
- **Canonical wins.** 19 method names appear in both lists with different params or results (including
  `prompt.submit`, `session.create`, `session.list`, `session.resume`, `session.events.since`,
  `approval.respond`). The method table uses the canonical entry. `Method::CANONICAL` records which one.
- **Legacy-only methods stay in the table** (`client.capabilities`, `session.delete`, `session.archive`,
  `session.title`, `session.close`). They are reachable only with the full interactive grant. Whether the
  canonical socket serves them is verified against a live gateway in the gateway phase (see Open items).

## Contract normalizations (in xtask, applied before typify)

1. `$ref` paths rewritten from `#/components/schemas/` to `#/$defs/`.
2. `anyOf` containing the empty schema `{}` collapses to `{}`. `{}` already accepts every value and typify
   cannot flatten the mix (`MessageCompletePayload.text`).
3. String `title` fields are dropped. Pydantic stamps inline enums with titles like "Kind"; typify names types
   from titles, so unrelated enums collided (`FreeTierClaimNudgeParams.kind` failed to deserialize its default).
4. `additionalProperties: false` is dropped from struct schemas. Structs we send can only carry declared
   fields; structs we receive must accept fields added by newer Hermes, which the TRD's compatibility rule allows.
5. A `default: false` bool is annotated `skip_serializing_if = Not::not` after generation, so default-false flags
   (`queued`, `omit_messages`, `voice_turn`) are omitted from requests. The schema default is false, so this is equivalent.

## Consequences

- Optional params serialize with `skip_serializing_if`, so unset keys are absent. The gateway refuses unknown keys
  (4000/4001), so this matters.
- Required-but-nullable results use `deserialize_with = Option::deserialize`, which still requires the key.
- Method structs are named from the method (`session.events.since` -> `SessionEventsSince`); server requests are
  prefixed `Srq` and events `Ev`. Codegen fails on a name collision or a type typify did not emit.
- `plugin.{id}.{name}` is not generated; it is dispatched dynamically with open params.

## Resolved against a live v0.23.5 gateway (2026-12-01)

- `client.capabilities` (legacy-only in the contract) works on the canonical socket and is part of the handshake.
- Rename, archive, pin, mark-unread and delete are `session.mutate` operations (`rename`, `archive`, `sidebar`,
  `delete`), so the legacy `session.title`, `session.archive`, `session.delete` and `session.close` are not used.
- Typed `session.list` and `session.resume` parse real responses (`examples/live_probe.rs`, read-only).

## Open items

- Integration job against a real gateway with a stub provider in CI (temp `HERMES_HOME`).
