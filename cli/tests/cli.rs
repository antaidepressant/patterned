//! Runs the binary `patterned` in temporary projects, from the config file to the written files.

mod project;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use self::project::Project;

/// A config file that selects the choice `mod-files/self-named-rust`.
const CONFIG_SELF_NAMED: &str = "choices = [\"mod-files/self-named-rust\"]\n";
/// A config file that selects the choice `writing-style/ste`.
const CONFIG_STE: &str = "choices = [\"writing-style/ste\"]\n";
/// The output of `check` for a project in sync.
const IN_SYNC: &str = "The project is in sync with patterned.toml.\n";
/// The lock file of a project without items.
const LOCK_EMPTY: &str = concat!("patterned = \"", env!("CARGO_PKG_VERSION"), "\"\n");
/// The lock file of `CONFIG_STE`.
const LOCK_STE: &str = concat!(
    "patterned = \"",
    env!("CARGO_PKG_VERSION"),
    "\"\n\n[choices]\n\"writing-style/ste\" = 1\n",
);
/// The result of a command that succeeds and prints nothing.
const SILENT: (bool, String, String) = (true, String::new(), String::new());
/// The teardown text of the choice `mod-files/self-named-rust`.
const TEARDOWN: &str = "## Teardown of the choice `mod-files/self-named-rust`\n\nDelete `mod_module_files` from `[lints.clippy]`.\n";

#[test]
fn a_failed_sync_or_check_prints_only_an_error_and_changes_no_file() {
    let newer: &[_] = &[
        ("patterned.toml", ""),
        ("patterned.lock", "patterned = \"99.0.0\"\n"),
    ];
    let newer_format: &[_] = &[
        ("patterned.toml", "adapters = [\"a-rust\"]\n"),
        (
            "patterned.lock",
            "patterned = \"99.0.0\"\n\n[adapters]\na-rust = 1\n",
        ),
    ];
    let newer_error = concat!(
        "error: patterned.lock comes from patterned 99.0.0, which is newer than this binary, patterned ",
        env!("CARGO_PKG_VERSION"),
        ": install patterned 99.0.0 or newer\n",
    );
    let newer_item_lock = LOCK_STE.replace("= 1", "= 2");
    let newer_item: &[_] = &[
        ("patterned.toml", CONFIG_STE),
        ("patterned.lock", &newer_item_lock),
    ];
    let newer_item_error = "error: patterned.lock holds version 2 of the choice `writing-style/ste`, but this binary has only version 1: install or build a newer patterned\n";
    let lock_without_config = "error: patterned.toml does not exist, but patterned.lock does: restore patterned.toml, or create it with empty lists to remove each item\n";
    let no_config = "error: patterned.toml does not exist in ";
    let cases = [
        (&[][..], "check", no_config),
        (&[][..], "sync", no_config),
        (newer, "check", newer_error),
        (newer, "sync", newer_error),
        (newer_format, "check", newer_error),
        (newer_format, "sync", newer_error),
        (newer_item, "check", newer_item_error),
        (newer_item, "sync", newer_item_error),
        (
            &[
                ("patterned.toml", ""),
                ("patterned.lock", "patterned = \"0.1.0\"\n\n[cho"),
            ][..],
            "sync",
            "error: patterned.lock breaks its format, so restore it, for example with `git restore patterned.lock`: patterned.lock: TOML parse error",
        ),
        (
            &[("patterned.lock", LOCK_EMPTY)][..],
            "check",
            lock_without_config,
        ),
        (
            &[("patterned.lock", LOCK_EMPTY)][..],
            "sync",
            lock_without_config,
        ),
        (
            &[("patterned.toml", "choices = [\"unknown-rust\"]\n")][..],
            "sync",
            "error: patterned.toml: the library has no choice `unknown-rust`\n",
        ),
    ];

    for (files, command, error) in cases {
        let project = Project::new(files);
        let before = project.files();

        let (success, output, stderr) = project.run(command);

        assert!(
            !success && output.is_empty() && stderr.starts_with(error),
            "{stderr}"
        );
        assert_eq!(project.files(), before, "{error}");
    }
}

#[cfg(unix)]
#[test]
fn a_failure_before_the_lock_file_prints_the_texts_again_at_the_next_sync() {
    use std::os::unix::fs::PermissionsExt;

    let project = Project::new(&[("patterned.toml", CONFIG_SELF_NAMED)]);
    project.run("sync");
    let lock = project.read("patterned.lock");
    project.write("patterned.toml", CONFIG_STE);
    let skill = project.path(".claude/skills/patterned/SKILL.md");
    project.write(".claude/skills/patterned/SKILL.md", "changed");
    fs::set_permissions(&skill, fs::Permissions::from_mode(0o444)).unwrap();

    let (success, _, _) = project.run("sync");
    let unchanged = project.read("patterned.lock") == lock;
    fs::set_permissions(&skill, fs::Permissions::from_mode(0o644)).unwrap();

    assert!(!success);
    assert!(unchanged);
    assert_eq!(project.run("sync").1, TEARDOWN);
}

#[test]
fn an_empty_lock_file_counts_as_a_missing_one() {
    let project = Project::new(&[("patterned.toml", ""), ("patterned.lock", "")]);

    assert_eq!(project.run("sync"), SILENT);
    assert_eq!(project.read("patterned.lock"), LOCK_EMPTY);
    assert_eq!(project.read("patterned.toml"), "");
}

#[test]
fn check_and_a_second_sync_pass_after_sync_and_change_no_file() {
    let project = Project::new(&[(
        "patterned.toml",
        "choices = [\"mod-files/self-named-rust\"]\nlayers = [\"clients-rust\"]\n",
    )]);
    project.run("sync");
    let before = project.files();

    assert_eq!(
        project.run("check"),
        (true, IN_SYNC.to_owned(), String::new())
    );
    assert_eq!(project.run("sync"), SILENT);
    assert_eq!(project.files(), before);
}

#[test]
fn check_fails_after_a_change_of_the_config_file_or_a_manual_edit_and_shows_it_and_names_sync() {
    for (path, from, to, start, part) in [
        (
            "patterned.toml",
            "\"writing-style/ste\"",
            "",
            "patterned.lock holds the choice `writing-style/ste`, but patterned.toml does not select it\n",
            ".claude/rules/patterned/docs.md is no file of sync, and sync deletes it\n",
        ),
        (
            ".claude/rules/patterned/docs.md",
            "## ",
            "## Edited ",
            ".claude/rules/patterned/docs.md differs from the file of sync:\n--- .claude/rules/patterned/docs.md\n+++ .claude/rules/patterned/docs.md (sync)\n",
            "\n-## Edited Simplified Technical English (`writing-style/ste`)\n+## Simplified Technical English (`writing-style/ste`)\n",
        ),
    ] {
        let project = Project::new(&[("patterned.toml", CONFIG_STE)]);
        project.run("sync");
        project.write(path, &project.read(path).replacen(from, to, 1));

        let (success, output, _) = project.run("check");

        assert!(
            !success && output.starts_with(start) && output.contains(part),
            "{output}"
        );
        assert!(output.ends_with(
            "Run `patterned sync` to bring the project to the state of patterned.toml.\n"
        ));
    }
}

#[cfg(unix)]
#[test]
fn sync_deletes_a_symbolic_link_in_the_rules_folder_but_not_its_target() {
    let outside = Project::new(&[("a.md", "outside")]);
    let project = Project::new(&[
        ("patterned.toml", ""),
        (".claude/rules/patterned/docs.md", ""),
    ]);
    project.link(".claude/rules/patterned/linked", outside.folder.path());

    assert!(project.run("sync").0);
    assert!(!project.exists(".claude/rules/patterned/linked"));
    assert!(project.path(".claude/rules/patterned").is_dir());
    assert_eq!(outside.read("a.md"), "outside");
}

#[test]
fn sync_deletes_each_file_of_the_skill_folder_that_the_release_does_not_have() {
    let project = Project::new(&[
        ("patterned.toml", ""),
        (
            ".claude/skills/patterned/library/choices/docs/old-rust.md",
            "old",
        ),
        (
            ".claude/skills/patterned/examples-rust/pattern/gone-rust/Cargo.toml",
            "",
        ),
        (
            ".claude/skills/patterned/examples-rust/target/debug/x",
            "build output",
        ),
    ]);

    let (_, output, _) = project.run("check");
    project.run("sync");

    assert!(output.contains(".claude/skills/patterned/library/choices/docs/old-rust.md is no file of sync, and sync deletes it\n"));
    assert!(!project.exists(".claude/skills/patterned/library/choices/docs/old-rust.md"));
    assert!(!project.exists(".claude/skills/patterned/examples-rust/pattern/gone-rust"));
    assert!(project.exists(".claude/skills/patterned/examples-rust/pattern"));
    assert!(project.exists(".claude/skills/patterned/examples-rust/target/debug/x"));
}

#[test]
fn sync_deletes_each_other_file_in_the_folder_of_the_rules_files() {
    let project = Project::new(&[
        ("patterned.toml", CONFIG_STE),
        (".claude/rules/patterned/old/stale.md", "stale"),
        (".claude/rules/own.md", "own"),
    ]);

    project.run("sync");

    assert_eq!(
        project.paths(".claude/rules"),
        [
            ".claude/rules/own.md",
            ".claude/rules/patterned/docs.md",
            ".claude/rules/patterned.md",
        ]
        .map(PathBuf::from),
    );
}

#[test]
fn sync_gives_a_generated_file_its_name_also_when_a_name_in_other_case_exists() {
    let project = Project::new(&[
        ("patterned.toml", CONFIG_STE),
        (".claude/rules/patterned/Docs.md", "old"),
        (".claude/rules/patterned/.hidden.md", "old"),
    ]);

    project.run("sync");

    assert_eq!(
        project.paths(".claude/rules/patterned"),
        [Path::new(".claude/rules/patterned/docs.md")],
    );
    assert_eq!(
        project.run("check"),
        (true, IN_SYNC.to_owned(), String::new())
    );
}

#[test]
fn sync_prints_the_teardown_text_of_a_removed_item_and_the_setup_text_of_an_added_item() {
    let project = Project::new(&[("patterned.toml", CONFIG_SELF_NAMED)]);

    let (_, setup, _) = project.run("sync");
    project.write("patterned.toml", CONFIG_STE);
    let (_, teardown, _) = project.run("sync");

    assert_eq!(
        setup,
        "## Setup of the choice `mod-files/self-named-rust`\n\nAdd `mod_module_files = \"deny\"` to `[lints.clippy]` in `Cargo.toml`. Move each `<path>/mod.rs` outside `tests/` to `<path>.rs`.\n",
    );
    assert_eq!(teardown, TEARDOWN);
    assert_eq!(project.read("patterned.lock"), LOCK_STE);
}

#[cfg(unix)]
#[test]
fn sync_refuses_to_write_or_delete_through_a_symbolic_link() {
    for (link, target, files) in [
        (
            ".claude/rules/patterned",
            ".",
            &[("patterned.toml", "")][..],
        ),
        (
            ".claude/rules/patterned.md",
            "SKILL.md",
            &[("patterned.toml", "")][..],
        ),
        (
            ".claude/skills/patterned",
            ".",
            &[("patterned.toml", "")][..],
        ),
    ] {
        let outside = Project::new(&[("SKILL.md", "outside")]);
        let project = Project::new(files);
        project.link(link, &outside.path(target));
        let before = project.files();

        let error = format!(
            "error: {link} is a symbolic link: patterned follows no link in the files and folders that `sync` writes\n"
        );
        assert_eq!(project.run("sync"), (false, String::new(), error));
        assert_eq!(project.files(), before, "{link}");
        assert_eq!(outside.read("SKILL.md"), "outside");
    }
}

#[test]
fn sync_with_an_empty_config_file_writes_the_lock_file_the_rule_and_the_skill() {
    let project = Project::new(&[("patterned.toml", "")]);

    assert_eq!(project.run("sync"), SILENT);

    assert_eq!(project.read("patterned.toml"), "");
    assert_eq!(project.read("patterned.lock"), LOCK_EMPTY);
    assert!(
        project
            .read(".claude/rules/patterned.md")
            .starts_with("# patterned\n")
    );
    assert!(project.exists(".claude/skills/patterned/SKILL.md"));
    assert!(project.exists(".claude/skills/patterned/library/choices/docs/writing-style/ste.md"));
    let target = |path: &PathBuf| path.iter().any(|part| part == "target");
    assert!(!project.paths("").iter().any(target));
}

#[test]
fn sync_works_in_the_current_folder_and_fails_in_a_subfolder() {
    let project = Project::new(&[("patterned.toml", CONFIG_STE), ("sub/a.md", "")]);
    let before = project.files();

    let (success, output, error) = project.run_in("sub", "sync");

    assert!(
        !success
            && output.is_empty()
            && error.starts_with("error: patterned.toml does not exist in "),
        "{error}"
    );
    assert_eq!(project.files(), before);
    assert!(project.run_in("", "sync").0);
    assert_eq!(project.read("patterned.lock"), LOCK_STE);
}

#[test]
fn sync_works_on_the_folder_that_patterned_root_names_and_refuses_a_missing_one() {
    let project = Project::new(&[("patterned.toml", CONFIG_STE)]);
    let elsewhere = Project::new(&[]);
    let sync = |root: &Path| {
        elsewhere.output(
            Command::new(env!("CARGO_BIN_EXE_patterned"))
                .arg("sync")
                .current_dir(elsewhere.folder.path())
                .env("PATTERNED_ROOT", root),
        )
    };

    assert!(sync(project.folder.path()).0);
    assert_eq!(project.read("patterned.lock"), LOCK_STE);
    let missing = project.path("missing");
    assert_eq!(
        sync(&missing),
        (
            false,
            String::new(),
            format!(
                "error: PATTERNED_ROOT must name an existing folder, not `{}`\n",
                missing.display()
            ),
        ),
    );
    assert!(!missing.exists());
    assert!(elsewhere.files().is_empty());
}
