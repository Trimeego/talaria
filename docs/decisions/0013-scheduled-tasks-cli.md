# 0013: Scheduled tasks through Hermes's command line

Status: superseded by ADR 0014 (2026-12-03)

## Context

The user asked for a new Scheduled tasks screen:
- a plain list of tasks with + at the top right;
- a panel that slides in to add a task;
- a multi-line, editable prompt;
- a catalog of curated prompts;
- the model a task runs on;
- run now.

The gateway's `cron.manage` (Hermes v0.23.5) takes only `list`, `add`, `pause`, `resume` and `remove`, and `add` takes only a name, a schedule, a prompt, a repeat count, continuity and delivery. Anything else is refused with 4016.

Hermes's tool underneath (`cronjob_tools.cronjob`) does pin a model and provider, set a working folder, update a job and run it now. Hermes Desktop reaches these through Hermes's web dashboard API, which Talaria does not use.

`cron.manage list` returns only a prompt preview: the first 100 characters, followed by `...`. Hermes stores and runs the whole prompt; only that answer is cut short.

## Decision

- **Add** stays with the gateway (`cron.manage add`), so the prompt travels as JSON.
- **Model, folder, edits and Run now** run `hermes [--profile p] cron edit|run` (`talaria_gateway::hermes_cli`). These are offered for this Mac's profiles only, as Providers' setup is.
- **Finding `hermes`:** it is located once through the login shell (`command -v hermes`, falling back to `~/.local/bin/hermes`). It is then run directly with an argument list (`talaria_core::cron_tasks::edit_args` / `run_args`), never through a shell, so the user's shell (fish included) and the prompt's characters do not matter.
- **Arguments:**
  - Every value is passed as `--flag=value`, so text starting with `-` is never read as a flag.
  - Profile, job id, model and provider must be plain tokens.
  - Text may hold no control characters other than newline and tab.
  - The folder must be absolute.
- **Clearing a model:** an empty `--model=` with an empty `--provider=` goes back to the profile's default model.
- **Run now** runs `hermes cron run`, which runs the job to its end in that process (about as long as an agent turn). It is started in its own process group, with no timeout and no kill on drop, because cutting it off would leave the run marked as claimed. The result arrives in the Inbox like any scheduled run.
- **Edit and prompts:** a prompt is put back into the editor only when the preview is the whole prompt. Otherwise the field starts empty, and empty keeps the stored prompt; saving a preview would cut the stored prompt to 100 characters.
- **Model after add:** if setting the model or folder fails after the add succeeded, the task stays (on the default model) and its row says so.
- **Presets** are Talaria's own (`cron_tasks::PRESETS`), written for this purpose. Each prompt stands alone (a run has no chat history and cannot ask questions) and reports without changing anything.
- **Never logged:** command-line output and prompts.

Checked against Hermes v0.23.5 in a throwaway `HERMES_HOME`:
- a prompt starting with `-` and holding a newline was stored as typed;
- a model was set, and then cleared with the empty pair;
- a folder was set;
- `cron run` finished in about 7 s.

## Consequences

- Hermes's `cron` command line is now a compatibility surface beside the gateway contract. The Hermes-update validation (backlog) must check `cron edit` and `cron run` and their flags.
- SSH remotes keep add, pause, resume and remove, but not model, folder, edit or Run now. Running the same command line over the remote's ssh connection would add them.
- A gateway that one day serves `update`/`run` in `cron.manage` replaces the command line for both.
