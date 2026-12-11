# runs

The runs test the skill `patterned` on generated applications. `GLOSSARY.md` of the repository, section "Testing", defines the terms.

## Generations

1. `gen0` holds the interactive tests. A person works with a model in live sessions on `gen0/PROMPT.md` and `gen0/patterned.toml`. `gen0/CLAUDE.md` holds the rules of each session. Never commit `gen0`, except `gen0/CLAUDE.md`.
2. `gen1` is the baseline. Its runs get the prompt in `gen1/PROMPT.md`, but no skill, no rule and no selection.
3. Each `gen<N>` with N > 1 holds one prompt in `PROMPT.md` and one selection in `patterned.toml`. Its runs get the skill `patterned`, its rule and the selection. The user names the models of each generation.
4. `domains.txt` of a generation lists the domains that the application of the prompt needs, one domain on each line, for example `api.frankfurter.dev`.

## Tasks

1. To start a session of gen0, run `mise run discover <model>`, for example `mise run discover claude-opus-5-5`. `mise run clean` deletes the sessions of gen0.
2. To create the next generation from the prompt, the selection and the domains of gen0, run `mise run promote`.
3. To run a generation on one model, run `mise run gen <N> <model>`, for example `mise run gen 2 claude-opus-5-5`. Run the task once for each model that the user names. Start the runs of all models at the same time, each in the background, and wait until all of them end.
4. The task gen writes the run into `gen<N>/<model without "claude-">-xhigh/run<M>/`, and the transcript into `run<M>.jsonl` next to it. M is the next free run number of the model.
5. After the run, the task gen runs `cargo check --all-targets` on the app. The task fails when the app does not compile.
6. `mise run test` builds, tests and starts each run, in the sandbox of `claude-genN-profile.json`.

## Isolation

1. The tasks run Claude Code and cargo in a nono sandbox: gen and test in the profile `claude-genN-profile.json`, and discover in the profile `claude-gen0-profile.json`. Each profile is an allow list on the profile `default` of nono.
2. A run of gen can read and write only its own folder and the folder `run<M>.sandbox/` next to it, which holds its `CARGO_HOME` and its `TMPDIR`. It can read the Claude Code binary, the Rust toolchain and the login in the Keychain. It cannot read the rest of this repository, other runs, `~/.claude` or `~/.cargo`.
3. A run gets only the environment variables in `allow_vars` of its profile. It reaches only the domains in `allow_domain` of its profile and in `domains.txt` of its generation, through the proxy of nono: no other host, and no service on localhost.
4. The flags of the tasks remove the inputs that are not files: `--strict-mcp-config` the MCP servers, and `autoMemoryEnabled: false` the auto memory.
5. A session of gen0 can also read the repository, and write the library, `gen0/`, `target/` and its transcript folder in `~/.claude/projects`. It cannot read `.git`, `.claude/rules/`, the CLAUDE.md files of the repository and of `runs/`, and the other generations. The paths of the profile count from the session folder `gen0/<model>/run<N>/`. The tasks refuse a run folder, a sandbox folder or a file of gen0 that is a link.
6. When a run fails on a path or a domain that the sandbox denies, nono prints the denial and the flag that grants it. If Claude Code or cargo needs the path or the domain, add it to the profile: a path to `filesystem`, a domain to `network.allow_domain`, a variable to `environment.allow_vars`. Grant no path of `~/.claude`, `~/.cargo` or this repository to genN.
