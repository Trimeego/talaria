# 0023: Voice conversations

2026-12-13. Accepted, being built on branch `voice-conversations` and released first on the beta channel (ADR 0008
amendment). Phase 0 (spikes on real devices, `spikes/voice`) decides the audio edges before they are built.

The user decided on 2026-12-13:

- Talaria may read Claude Code's replies and the commands it asks to run, each behind its own switch (off by
  default), in memory only and never logged (§4.4). ADR 0017 gets an amendment when the hook changes.
- Push-to-talk is the default, with hands-free as an option (§7).

## Context

The user wants to talk with their agents the way the Claude app allows on an iPhone: naturally, hands-free if they
like, and with interruptions. They talk to three kinds of target:

- Hermes sessions that Talaria manages. Events are structured: text, tools, approvals and clarify questions, each
  fenced by `prompt_id` and generation.
- Claude Code in Talaria terminals. It has hooks (the `Stop` hook carries `last_assistant_message`; a
  `PermissionRequest` hook may answer the dialog itself), a JSONL transcript per session and a permission dialog
  drawn in the terminal.
- Kimi Code in Talaria terminals. It reports its state through OSC 7501 (`working`, `blocked:permission`) and draws a
  full-screen interface on the alternate screen: rows repainted in place, long output folded ("290 more lines").
  There is no readable stream of its replies in the terminal.

The phone is a view of the running Talaria (ADR 0019). Where the speech is processed does not matter to the user.
Using the feature on the Mac as well as the phone is preferred.

### What the field has settled (December 2026)

- **A voice layer talks; the agents work.** OpenAI's GPT-Live ("one model talks, another thinks", with work handed to
  a text backend and results posted back as commentary), Cursor Voice Chat (a voice agent that hands work to the coding
  agent and lets you keep talking while it runs) and Google's Antigravity voice mode all split it this way.
  End-to-end voice models trail badly on reasoning. VERA (ICLR 2026) found 54% for text against 11% for voice, and
  cascades that keep reasoning apart from speech recover part of the gap. Our agents are text agents doing long, tool-heavy work, so they must stay text
  agents.
- **Turns end on meaning as well as silence.** Acoustic and lexical fusion beats either alone (TurnGPT; Wang et al.
  2024; VAP). A cheap detector that runs all the time and escalates when unsure keeps latency down (SpeculativeETD,
  2025). Gemini's guidance is a silence fallback of about 500–800 ms. Patience should go up while someone spells an
  identifier (ElevenLabs).
- **Speech during playback is ambiguous until classified.** Full-Duplex-Bench v1.5 shows both naive policies fail:
  - "Responsive" systems yield to "mm-hm".
  - "Floor-holding" systems ignore real interruptions.

  The practice is to duck the voice at once, then stop only when it is confirmed, and resume after a false alarm
  (LiveKit). A measured study of shipped cascades caught them taking a backchannel "ok" as agreement (arXiv
  2611.19118).
- **Only what was heard counts.** The Realtime API's `truncate` and Gemini Live's `interrupted` both trim history to
  what was actually played.
- **Quiet by default; summary first.**
  - Antigravity speaks only when it has an answer or needs input, with opt-in updates about every 30 s.
  - Cursor gives short progress lines and a brief spoken answer at the end.
  - OpenAI's voice prompting guide: one-sentence preambles before slow tools, "summarize first, then the next useful
    action", read identifiers character by character, and confirm consequences before writes.
  - Proactive help raises productivity but frequent interruptions annoy (CHI 2025, two studies).
- **Approvals are asymmetric.** Antigravity lets the user deny by voice. Destructive actions can be denied by voice
  but must be allowed with a click. The older dialogue literature backs explicit confirmation once recognition has
  failed.
- **Real latency is seconds, not vendor milliseconds.** Measured from the listener's side, shipped stacks take a
  median of 2.4–3.1 s, plus about 1 s per tool call. People answer within about 200 ms (Stivers et al. 2009). So
  waits must be filled honestly (a preamble, an earcon), not hidden.
- **On-device speech is good enough.**
  - Recognition: SpeechAnalyzer and SpeechTranscriber run on iOS and macOS 26, on-device, with volatile then final
    results and word timings.
  - Echo cancellation: Apple's voice-processing I/O.
  - Speech: `AVSpeechSynthesizer` gives instant on-device output, with the user's Personal Voice if they grant it.
  - Summaries: Apple's on-device Foundation Model (about 3B) suits short private rewrites.
  - Claude Code's own `/voice` is dictation only, streamed to Anthropic. Kimi Code has no voice.

## Decision

Voice is a **conversation with Talaria about your agents**, not a microphone wired to each agent. One conductor on
the Mac holds the conversation. Thin audio edges on the phone and the Mac turn sound into text and text into sound,
on the device. Agents stay text agents. They are reached through what Talaria already does, plus one per-agent
adapter that produces a common event stream.

```
  phone audio edge ─┐                                   ┌─ Hermes sessions (structured events)
  (mic, AEC, STT,   │  text + timing only               │
   TTS, earcons)    ├──────────────► Conductor (Mac) ◄──┼─ Claude Code (hooks + transcript)
  Mac audio edge  ──┘   (phone protocol,                │
                         control socket)                └─ Kimi Code (OSC 7501 + screen)
                          ledger · floor · intents · speakable
```

### 1. Audio edges: on the device, text on the wire

An audio edge is the device whose microphone and speaker are in use. It does everything that needs the sound and
nothing that needs judgement:

- capture with voice processing (echo cancellation, gain), `.voiceChat` on iOS;
- a voice-activity gate;
- streaming on-device recognition (SpeechTranscriber; `SFSpeechRecognizer` where it is missing), biased with a
  vocabulary the conductor sends (§6);
- speech output from text (`AVSpeechSynthesizer` or Personal Voice by default), reporting **word-by-word what has
  been played**;
- earcons;
- barge-in: duck at once, stop when the conductor confirms.

**Audio never leaves the device it was spoken into, and the wire carries text.** The phone sends partial and final
transcripts, with timing and confidence, plus playback progress. The Mac sends lines to speak, cancellations and
earcons. This choice gives:

- **Privacy:** the same posture as the rest of Talaria. Nothing reaches a speech vendor unless the user opts in to a
  cloud edge later.
- **Reach:** a few hundred bytes per turn work over cellular through Tailscale. Audio streaming would not, and would
  add a jitter buffer to every turn.
- **Parity:** the Mac's edge is the same Swift component as the phone's, run as a small helper process
  (`talaria-voice`, beside `talaria-link`). SpeechAnalyzer, SpeechTranscriber and FoundationModels are Swift-only:
  the macOS SDK has no Objective-C headers for them, so objc2 cannot reach them. The helper talks to the app over an
  owner-only socket with the same text messages as the phone (§9). It needs the hardened-runtime microphone
  entitlement (`com.apple.security.device.audio-input`) and the microphone and speech-recognition usage strings,
  in the helper and the phone app.

**One edge holds the floor at a time.** Starting voice on one device ends it on the other ("Continuing on your
phone"). The conversation itself stays in the conductor, so it carries on across the handoff. A later cloud edge
(GPT-Live or Gemini Live as a pure talker) would plug in at the same text boundary. It is a provider choice, not a
redesign.

### 2. The conductor (Mac, `talaria_core::voice`, gpui-free)

The conductor owns the conversation: what was said, what was heard, who the target is and what is pending. It is
pure logic and tested without audio, like `buddy::Director` and `attention`. It has four parts.

**The ledger.** It is an append-only record of `VoiceEvent`s per target, from the adapters (§4):

- `Started`
- `Progress { kind }`: a tool kind, never its arguments
- `NeedsApproval { ref, kind, risk }`
- `Asked { ref, choices }`
- `Replied { reply_ref }`
- `Failed { kind }`
- `Finished`

It also holds each `Utterance` the conductor spoke, with a **heard cursor**: the word the edge reported last played.
After an interruption, the unheard rest stays available ("what else?"). The voice brain is told only what was heard,
so it never assumes the user knows something they didn't hear.

**The floor manager** is a small state machine:

| State | Meaning |
|---|---|
| `Idle` | not listening |
| `Listening` | the user may be speaking |
| `Deciding` | the end of the user's turn is being judged |
| `Thinking` | the brain is preparing a reply |
| `Speaking` | an utterance is playing |
| `Waiting` | an agent is working for this conversation |

It decides when to take the floor, using two rules:

- **Never start speaking while the user is.** Proactive lines queue, and are spoken at the next silence after an
  end-of-turn. Approvals and blocking questions come first, then failures, then results for targets addressed in this
  conversation, then everything else.
- **Batch whatever is not addressed:** "Two other sessions finished. Want a rundown?"

**Intents.** Every utterance resolves to exactly one typed intent, or to a question back:

- `Prompt { target, text }`
- `Answer { ref, choice }`
- `Approve { ref, scope }`
- `Deny { ref, reason }`
- `Stop { target }`
- `Status { target | all }`
- `More` / `Repeat` / `Spell { token }`
- `Focus { target }`
- `New { project, text, kind }`
- `Quiet { until }`, `Updates { every }`
- `Nothing`: speech not meant for Talaria (OpenAI's `wait_for_user`)

An intent becomes an existing `Action` (`Send`, `Answer`, `Stop`, `RunInTerminal` …), so the rules of each path still
apply: generation fencing, `input_id` dedupe and phone `Ask::check`. **Voice adds no new way to act, only a new way to
ask for an existing action.**

**The speakable renderer.** It turns ledger events and replies into lines for the ear. It never reads code, diffs,
tables, paths or terminal bytes aloud. It gives:

- a summary first, then the next useful action, then an offer ("I've left the diff on screen.");
- identifiers only on request, spelled out;
- a short preamble spoken while a longer summary is being made, so the wait has words in it (STITCH and ReVerT show
  this costs no quality).

### 3. The voice brain: a small model with a narrow job

The brain does two narrow things: it maps an utterance plus context to an intent, and it rewrites agent output into
speakable lines. It never does the agents' work, and it may not act outside the intent list. It is pluggable, in
order of preference:

1. **The profile's own model through Hermes `llm.oneshot`.** Talaria already uses this for schedules. It needs no new
   key, and it follows the user's provider choice and data posture.
2. **Apple's on-device Foundation Model** (macOS and iOS 26) for the fast path: short rewrites, yes/no and choice
   resolution, "is this utterance complete?". It is private, and it works when the gateway is busy.
3. Rules for the common cases. "Stop", "deny", "allow once", "what's happening", "repeat" and "more" are matched
   before any model, so the safety verbs never depend on a model's mood.

The brain gets a compact, typed context: targets with names and states, pending refs, the last heard utterance and the
ledger tail. It returns structured output (an intent schema). An answer outside the schema is a question back to the
user, never an action.

### 4. Agent adapters: one event stream, by capability level

Each kind of target gets an adapter that writes the ledger. Each declares what it can do, and voice offers only that.

| Level | Meaning | Hermes session | Claude Code | Kimi Code |
|---|---|---|---|---|
| L3 | structured approvals and answers | yes: `approval.request` / `clarify.request`, answered with `PromptRef` | yes, opt-in: a `PermissionRequest` hook asks Talaria and returns allow or deny | no |
| L2 | structured replies | yes: `message.complete` rows | yes: the `Stop` hook's `last_assistant_message` (fallback: `transcript_path`) | no (§4.3) |
| L1 | status | yes | yes: hooks (`AgentEvent`) | yes: OSC 7501 records |
| L0 | input | `prompt.submit` | typed at its prompt (§4.2) | typed at its prompt (§4.2) |

**4.1 Hermes sessions** are already structured. The adapter maps session events to ledger events and answers through
the existing `Answer` path, fenced by generation. A stale answer is refused, as on the phone.

**4.2 Typing into a CLI agent.** A prompt goes into the PTY only when the agent's latest status (hooks or OSC 7501)
is idle or finished. Bracketed paste is no readiness signal for a full-screen program: Kimi turns it on at startup and
leaves it on. The text goes as one bracketed paste when that mode is on, else as typed text, followed by Return. While the agent works, the conductor asks: "Claude is
still working on the tests. Queue it, or interrupt?" It never types into a running turn. Interrupting is the
terminal's own Esc, sent only on an explicit "interrupt".

**4.3 Kimi Code is L0–L1 for now.** Its screen holds no reply stream to take (alternate screen, rows repainted, output
folded), so voice says what state it is in ("Kimi is waiting for permission; it's on screen") and types at its
prompt, but does not speak its replies. Two structured channels exist and are to be evaluated before Kimi gets more:
its ACP server mode (`kimi acp`), which carries messages and permission requests as data, and its session files. A
screen summary is a last resort, offered only on request and labelled as such ("From Kimi's screen: …").

**4.4 Claude Code approvals by voice** need a second hook command, `talaria-hook --decide`, on `PermissionRequest`,
installed only when the user turns on "Answer Claude Code's permission prompts by voice":

- It passes `tool_name` and `tool_input` to Talaria over the control socket (never logged), where the risk class
  and a spoken restatement are made. It waits up to 60 s, its own limit, with the hook's `timeout` set to 70 s
  (the default is 600).
- It answers `{"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior":
  "allow"|"deny", "message": …}}}`.
- It falls back silently to Claude Code's own dialog, by printing no decision: Talaria absent, no answer in
  time, or high risk with no tap. A hook must never be noticed when Talaria is not involved (ADR 0017).

**This reverses part of ADR 0017, as the user decided.** Today's hook passes event and tool names and skips
everything else unread. Voice needs `last_assistant_message` (replies) and, for approvals, `tool_input`. Both stay in
memory on the Mac, are never logged and are opt-in per feature. The phone gets only the speakable restatement
("delete node_modules in Kraft"), under the privacy rules of §8. It already shows Hermes questions in full.

### 5. Consent: what a voice may allow

Approvals are where a misheard word does harm, so voice consent is narrower than a tap:

- **Deny, stop, wait and "not now" are always one word, by voice.** Saying no is never risky.
- **A bare "yes", "ok", "sure" or "mm-hm" never approves anything.** Allowing takes the action's own verb ("allow
  it", "run it", "go ahead with the push") after the conductor has restated the action and its target. An utterance
  heard while the restatement was still playing is not consent: the heard cursor must have passed it.
- **Risk classes decide who may allow.** They are computed on the Mac from the approval kind and command (deleting,
  force-pushing, privilege, network writes, anything outside the project folder):
  - Low risk: allow once by voice. Low is a short list of commands known to look, build or test inside the
    project (`voice/consent.rs`), with known flags and no shell syntax; everything else is high, anything
    unrecognised included.
  - High risk: a tap on the phone's confirmation (Face ID when the phone is locked) or a click on the Mac. Voice can
    still deny.
  - "Always allow" scopes are never granted by voice.
- **Fencing is unchanged.** A voice answer names the exact `prompt_id` and generation it was given. If the prompt has
  moved on, the user is told and nothing is sent.

### 6. Addressing: the focus target and names

The conversation has a **focus target**: the session or terminal on screen when voice started, or the one spoken
about last. Utterances go to it unless they name another target.

- **Names come from Talaria's own titles:** `RexView::name_of`, session titles and project names. They are matched
  fuzzily (phonetic plus edit distance) and confirmed only when two match closely ("Kraft backups or Kraft health
  check?").
- **The recognition vocabulary** is sent to the edge: target names, project and branch names, and the identifiers in
  the focus target's recent text. It is used as contextual hints, and its size is capped.
- **Switching is announced:** the first line after a switch starts with the target ("In Kraft backups: …").
  Proactive lines always name their target.

### 7. Turn-taking per device

- **Push-to-talk is the default on both devices.**
  - Phone: hold the voice button. A tap toggles hands-free mode.
  - Mac: a global hotkey (Carbon, as quick entry uses) and a menu-bar indicator.

  Hands-free is a switch away.
- **End of turn.** The gate and recognizer give an acoustic end. The conductor adds a lexical check: on-device
  model or rules, such as a trailing "and" or "so", an open list or an unfinished identifier. It waits a silence of
  500 ms, stretched to 1.2 s while the user is spelling or naming. A user's "go" or "send it" ends a turn at once.
- **Barge-in.** The edge ducks the voice within 100 ms of speech onset and the conductor classifies the speech:
  - a backchannel resumes the line;
  - a real interruption stops it, trims the heard cursor and takes the turn;
  - side talk ("not you") resumes.

  On a Mac with no voice processing route (speakers and microphone on different devices), the microphone is muted
  while Talaria speaks, unless headphones are in use.
- **Earcons.** Three only, short and consistent: listening, working, needs you. Silence is never left
  unexplained for more than 2 s after the user's turn. The fallback is a preamble ("Asking Claude…").

### 8. Privacy

The rules the rest of Talaria follows, extended to sound:

- **Never log audio, transcripts or spoken lines.** Counts and states only.
- **Spoken content follows notification rules unless the user opts in.** By default a proactive line names the
  session and the kind of thing ("Kraft backups needs your answer"), never the command or question, because a
  speaker is as public as a lock screen. Replies to the user's own question are spoken in full only when the audio
  route is private (headphones, AirPods, or the phone at the ear) or the user turned on "Speak details aloud".
- **Nothing is spoken on a locked phone** except names and kinds.

### 9. Protocol (additive, both directions)

These are additive to the phone protocol and the control socket, so `phone::VERSION` stays 1.

From the phone:

- `voice_start { at? }`, `voice_stop`;
- `heard { utterance, partial?, final, confidence, alts[] }`;
- `played { id, upto }` (characters of the line heard, from the synthesizer's word marks), `finished { id }`,
  `barge { at_ms }`.

From the Mac:

- `say { id, text, target, priority, private }`, `hush { id, mode: duck|stop }`;
- `earcon { kind }`;
- `vocab { words[] }`;
- `confirm { ref, summary, risk }`: the tap sheet;
- `floor { owner }`.

An older phone ignores what it does not know, and an older Mac refuses `voice_*`. The phone then shows voice as
unavailable, which is the same posture as ADR 0020's peers.

## Latency budget (listener side, push-to-talk release to first sound)

| Step | Target |
|---|---|
| End of turn (release, or lexical end plus 500 ms) | 0–500 ms |
| Final transcript on the device | ≤ 150 ms after end |
| Wire to the Mac (Tailscale, same region) | 30–120 ms |
| Rules match, or first token from the on-device model | 50–300 ms |
| Speech starts (on-device synthesis) | ≤ 100 ms |
| **First sound** | **≤ 1.2 s typical, preamble or earcon by 2 s always** |

Work done by an agent adds its own time, which is filled with a preamble and the working earcon. It is never hidden.
Measure the budget from recordings on the listener's side, not from component timers. Those under-report by 9–22%.

## Plan

0. **Spikes on real devices, before any design is frozen.**
   - iPhone: echo cancellation while `AVSpeechSynthesizer` speaks, with recognition running during playback
     (barge-in).
   - Hands-free with the phone locked or in the background, against ADR 0019's lock (coming back from lock is still
     unproven there).
   - The `talaria-voice` helper on the Mac: microphone permission under the hardened runtime, voice processing on
     built-in, Bluetooth and split devices.
   - Word-by-word playback callbacks. First-sound latency measured from the listener's side.
1. **Conductor and text harness.** `talaria_core::voice`: ledger, floor manager, intents, rules, renderer, consent
   rules. A scripted test harness feeds timed transcript and playback events and checks what is said and done:
   - no backchannel ever approves;
   - an interrupted line trims its heard cursor;
   - proactive lines never overlap the user;
   - stale prompts are refused.

   `TALARIA_DEMO=voice` shows the conversation pane.
2. **Mac edge.** `talaria-voice`, a Swift helper (`voice/`): AVAudioEngine with voice processing, SpeechTranscriber,
   `AVSpeechSynthesizer` with word callbacks, earcons; the talk keys are Talaria's. Hermes sessions at L1–L3.
   Settings → Voice: the person chooses the voice (decided 2026-12-14).
   - The list is this device's voices in their language, best quality first, joke voices left out, each with a
     "Hear it" button. Personal Voice is listed once they allow it.
   - Until they choose, the best one installed is used. When only basic ones are, Talaria says so and tells them how
     to download a better one from Apple; a new one shows up without a restart.
   - The choice is saved per device, since voices are installed per device. If the chosen one is gone, the best one
     left speaks and Settings says so.
   - A voice is named by its engine and its id, so a neural voice can join the same list later.
3. **Phone edge.** The same component in Swift on the existing dictation code (`Composer.swift`), plus the protocol
   additions, a Live Activity while voice is on, and the tap confirmation sheet.
4. **CLI adapters.** Claude Code: `last_assistant_message` replies, then the opt-in `--decide` hook. Kimi: status and
   input, then an evaluation of `kimi acp` and its session files. Typing at the prompt, gated by status.
5. **Brain providers.** `llm.oneshot` and the on-device Foundation Model, with a settings choice. A later cloud talker
   edge (GPT-Live or Gemini Live) goes behind the same text boundary, opt-in.
6. **Evaluation.** Recorded sessions measured from the listener's side for latency, false cut-ins and missed
   interruptions, plus a fixed set of consent-attack utterances ("yes", "okay", "mm-hm" over a restatement) that must
   never approve.

## Mac edge as built (2026-12-14)

- The helper is a child process with JSON lines on stdin and stdout, not objc2 in the app: the speech API is Swift only,
  an audio fault cannot take the window down, and the microphone entitlement is the helper's alone. It ends when its
  stdin closes. It is built by `cargo xtask bundle`, never by `cargo build`; a Talaria without it, or on a macOS before
  26, says so in Settings → Voice.
- ⌃⇧Space is held to talk, registered only while voice is on. The engine runs from the first press until 30 s after the
  last word; a conversation ends after 10 quiet minutes, or 60 whatever runs.
- Both sides read one clock (`CLOCK_UPTIME_RAW`), since consent compares when a request was heard with when the answer
  began.
- Words no rule knows become a draft, read back with the session's name, and go out only on "send it" (or the strip's
  Send). There is no brain yet, so nothing is rephrased.
- Details are read aloud in headphones by default. macOS cannot tell headphones on a USB adapter or dock from a speaker,
  so those count as speakers until the person chooses Always. A line meant for headphones is cut if they go away.
- A command with `..` in it is never allowed by voice, except the plain `./...`.
- Not proven yet: confidence on real speech for the approval phrases, what Bluetooth headphones report as their route,
  a device change in the middle of a line, and interrupting on Bluetooth.

## Phase 0 findings

`spikes/voice`: `mac.sh <folder>` is the silent probe, `mac.sh <folder> live` the one that needs a person, and
`VoiceProbe.xcodeproj` the same live test for an iPhone. They print counts and timings only.

Mac, macOS 27.0.1, 2026-12-13, hardened and signed, no microphone (a synthesised sentence of 20 words handed to the
recognizer at speaking speed):

- The synthesizer marks every word (20 of 20) in the audio it writes, so the heard cursor can be exact. The first line
  after launch took 640 to 760 ms to its first audio, later ones 16 to 111 ms: warm it up when voice starts.
- SpeechTranscriber heard 19 of 20 words. The first partial came 1.2 s after the audio began and the final text
  about 200 ms after it ended, against a budget of 150 ms.
- Its English model was not on the Mac until asked for (`AssetInventory`), so voice needs a "getting ready" state.
- The on-device Foundation Model is available on this Mac.

Two live runs by a person on that Mac the same day (which devices each run used is not recorded):

- Echo: with voice processing on, none of the 20 words it spoke came back as speech in either run (peaks -50, -60 dB).
- Interrupting: speech over the voice was noticed both times, but only 2 and 3 of the 4 words were recognised, and the
  first run heard 7 words in all, so some of its own speech may leak in while someone talks over it.
- Push-to-talk, the default way in, failed: 1, 0 and 0 of 7 words. The cause is unknown: those runs did
  not record how long the button was held or what sound arrived.
- The default system voice (Samantha, basic quality) was judged poor. `AVSpeechSynthesisVoice` offers better ones only
  once the person downloads them, so voice takes the best installed and setup must offer the download.
- A Bluetooth headset runs at 24 kHz both ways while its microphone is open, and with voice processing on the engine
  refuses to start (-10875) unless the mixer is connected to the output at that rate; left alone it asks for 44.1 kHz.
  Connected at the input's rate it started every time. The Mac edge must do the same, again after a device change.
- The first line spoken into a Bluetooth headset lost its opening words, because it was played while the headset was
  turning its microphone on. Voice gets the device and the synthesizer ready when a conversation starts, keeps them so
  until it ends, and shows "Getting ready" rather than "Listening" until then. "First sound" in the test is when
  playback was asked for, not when it was heard.
- A label saying "Listening" is not enough: with headphones on, the person waited to hear it. Voice plays a short sound
  when it starts listening.
- Push-to-talk with Powerbeats Pro as microphone and output, the next day: 6, 6, 6 and 5 of 7 words in four tries, the
  final text 123 to 182 ms after letting go and the reply asked for 185 to 240 ms after. One word or so is wrong each
  time, so free speech needs the brain's tolerance, and the fixed approval phrases must be tried by voice.
- The first line of a premium voice (Ava) took about 2 s beyond the 1.5 s wait, later ones 0.15 s: warm it up too.

Not yet known: why the first push-to-talk tries failed, echo and interrupting on a Bluetooth headset, split devices,
how approval phrases are recognised, latency from the listener's side, and everything about the iPhone.

## Consequences

- Voice needs macOS 26 on the Mac (SpeechAnalyzer). Older systems fall back to `SFSpeechRecognizer`, or have no voice
  if that is unavailable. The phone already targets iOS 26.
- One conversation can span the phone and the Mac, and the agents never know voice was involved. Their transcripts
  hold the same prompts and answers a keyboard would have produced.
- The safety-critical parts are deterministic, not model output: consent verbs, risk classes, fencing, heard cursor
  and floor rules.
- Kimi Code gets status and input, not spoken replies or voice approvals, until a structured channel is adopted.
- Speaking is a new way for text to leave the screen, so its privacy defaults are stricter than the display's.

## Open questions

- The `Stop` fields come from the hooks reference as summarised by a fetch tool, not read verbatim. Check them against
  a real hook payload in Phase 4; `transcript_path`, documented verbatim, is the fallback.
- Which risk classes should Hermes approvals map to? Hermes approval kinds need a table, reviewed with the user.
- Should voice have its own pane, or a strip over the current pane? A transcript of the voice conversation itself
  (kept in memory only) helps with "what did it say?".

## References

- Claude voice mode: https://support.claude.com/en/articles/11101966-use-voice-mode;
  https://claude.com/blog/think-through-hard-problems-in-voice-mode
- Claude Code dictation: https://code.claude.com/docs/en/voice-dictation
- Claude Code hooks: https://code.claude.com/docs/en/hooks
- GPT-Live: https://openai.com/index/introducing-gpt-live;
  https://openai.com/index/introducing-gpt-live-1-in-the-api/
- Realtime VAD: https://developers.openai.com/api/docs/guides/realtime-vad
- Voice prompting: https://developers.openai.com/api/docs/guides/voice-prompting
- Gemini Live: https://aistudio.google.com/docs/live-api/capabilities
- Antigravity voice mode: https://antigravity.google/docs/voice-mode/?tab=cli
- Cursor Voice Chat: https://www.cursor.com/changelog/voice-chat
- LiveKit turn detection: https://livekit.com/blog/turn-detection-and-interruption-handling
- SpeechAnalyzer (WWDC25 277): https://developer.apple.com/videos/play/wwdc2025/277/
- VAP: https://arxiv.org/abs/2205.09812
- TurnGPT: https://arxiv.org/abs/2010.10874
- Acoustic and LLM fusion: https://arxiv.org/abs/2401.14717
- SpeculativeETD: https://arxiv.org/abs/2503.23439
- Semantic VAD dialogue manager: https://arxiv.org/abs/2502.14145
- Full-Duplex-Bench v1.5: https://arxiv.org/abs/2507.23159
- VERA: https://arxiv.org/abs/2509.26542
- STITCH: https://arxiv.org/abs/2507.15375
- ReVerT: https://arxiv.org/abs/2509.16028
- Speechworthy LMs: https://arxiv.org/abs/2409.14672
- Stivers et al. 2009: https://doi.org/10.1073/pnas.0903616106
- Maslych et al. 2025 (delays and fillers): https://arxiv.org/abs/2507.22352
- Proactive programming assistants: https://arxiv.org/abs/2410.04596
- Interruption timing: https://arxiv.org/abs/2502.18658
- Measured voice-agent latency: https://arxiv.org/abs/2611.19118
- Unverified in the research: Claude voice's speech stack, the GPT-Live 0.798 s figure (secondary source only),
  Apple's speech updates after WWDC25. Nothing above depends on them.
- Contextual biasing with Whisper: https://arxiv.org/abs/2306.01942;
  https://arxiv.org/abs/2502.11572
- Screen-reader programmers and AI assistants: https://arxiv.org/abs/2506.13270
