# gen0

gen0 is the interactive generation of patterned. A person works with a model in live sessions on `PROMPT.md` and `patterned.toml` of this folder. Each session runs in a session folder `<model>/run<N>/` below this folder. From a session folder, the repository of patterned is `../../../..`. The selection of a session is `patterned.toml` of this folder; `.claude/skills/patterned/examples-rust/patterned.toml` is the selection of the executable examples.

1. For the section "Library" of the actions of the skill `patterned`, the session folder counts as the patterned repository.
2. For the build check of the library, run `cargo build --manifest-path ../../../../Cargo.toml`.
3. In a session folder, `.claude/skills/patterned` is a link to `../../../../.claude/skills/patterned`, and `patterned.toml` is a link to `../../patterned.toml`. Claude Code does not write through a link to a file: edit the target path.
4. A sandbox (nono, `runs/claude-gen0-profile.json`) allows writes only to the session folder, its sandbox folder `run<N>.sandbox/`, the library, gen0 and `target/` of the repository. It allows only the domains of the profile and of `gen0/domains.txt`. mise does not run in it: ask the person to run a mise task, for example `mise run examples/rust`.
