use std::env;
use std::fs;
use std::ops::Range;
use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;
use syn::spanned::Spanned;
use syn::{Attribute, Item, UseTree};

const LINTS: [&str; 2] = [
    "clippy::arbitrary_source_item_ordering",
    "clippy::items_after_test_module",
];

#[derive(Debug)]
struct Checks {
    findings: usize,
    formatted: Option<bool>,
    other: Vec<String>,
}

struct Example {
    dir: PathBuf,
    lib: PathBuf,
    sorted: String,
}

struct Swap {
    first: Range<usize>,
    label: String,
    second: Range<usize>,
}

struct Swaps<'a> {
    list: Vec<Swap>,
    text: &'a str,
}

impl Checks {
    fn complain(&self) -> bool {
        self.findings > 0 || self.formatted == Some(false)
    }
}

impl Example {
    fn checks(&self, targets: &[&str]) -> Checks {
        let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
        let run = |args: &[&str]| {
            Command::new(&cargo)
                .current_dir(&self.dir)
                .args(args)
                .output()
                .expect("cargo starts")
        };
        let clippy = run(&[&["clippy", "--message-format=json", "--quiet"], targets].concat());
        let (findings, other): (Vec<Value>, Vec<Value>) = String::from_utf8_lossy(&clippy.stdout)
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .filter(|message| message["reason"] == "compiler-message")
            .map(|mut message| message["message"].take())
            .filter(|diagnostic| {
                diagnostic["spans"]
                    .as_array()
                    .is_some_and(|spans| !spans.is_empty())
            })
            .partition(|diagnostic| LINTS.iter().any(|lint| diagnostic["code"]["code"] == *lint));

        let mut other: Vec<String> = other
            .iter()
            .map(|diagnostic| {
                diagnostic["rendered"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect();
        if !clippy.status.success() && findings.is_empty() && other.is_empty() {
            other.push(String::from_utf8_lossy(&clippy.stderr).into_owned());
        }

        Checks {
            findings: findings.len(),
            formatted: findings
                .is_empty()
                .then(|| run(&["fmt", "--check"]).status.success()),
            other,
        }
    }

    fn new() -> Self {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let lib = dir.join("src/lib.rs");
        let sorted = fs::read_to_string(&lib).expect("src/lib.rs is readable");

        Self { dir, lib, sorted }
    }

    fn write(&self, text: &str) {
        fs::write(&self.lib, text).expect("src/lib.rs is writable");
    }
}

impl Swap {
    fn apply(&self, text: &str) -> String {
        [
            &text[..self.first.start],
            &text[self.second.clone()],
            self.gap(text),
            &text[self.first.clone()],
            &text[self.second.end..],
        ]
        .concat()
    }

    fn gap<'t>(&self, text: &'t str) -> &'t str {
        &text[self.first.end..self.second.start]
    }

    fn headline(text: &str) -> &str {
        let mut depth = 0_usize;
        for line in text.lines().map(str::trim) {
            if depth == 0 && !line.starts_with("#[") {
                return line;
            }
            depth += line.matches(['[', '(']).count();
            depth = depth.saturating_sub(line.matches([']', ')']).count());
        }

        ""
    }

    fn new(text: &str, first: &impl Spanned, second: &impl Spanned) -> Self {
        let first = first.span().byte_range();
        let second = second.span().byte_range();
        assert!(first.end <= second.start, "the neighbors overlap");
        let label = format!(
            "`{}` <-> `{}`",
            Self::headline(&text[first.clone()]),
            Self::headline(&text[second.clone()])
        );

        Self {
            first,
            label,
            second,
        }
    }
}

impl<'a> Swaps<'a> {
    fn has_glob(tree: &UseTree) -> bool {
        match tree {
            UseTree::Glob(_) => true,
            UseTree::Group(group) => group.items.iter().any(Self::has_glob),
            UseTree::Path(path) => Self::has_glob(&path.tree),
            _ => false,
        }
    }

    fn items(&mut self, items: &[Item]) {
        for pair in items.windows(2) {
            let swap = Swap::new(self.text, &pair[0], &pair[1]);
            let unchecked = match pair {
                [Item::Impl(_), Item::Impl(_)] => true,
                [Item::Use(first), Item::Use(second)] => {
                    Self::has_glob(&first.tree)
                        || Self::has_glob(&second.tree)
                        || swap.gap(self.text).contains("\n\n")
                }
                [Item::Use(import), _] | [_, Item::Use(import)] => Self::has_glob(&import.tree),
                _ => false,
            };
            if !unchecked {
                self.list.push(swap);
            }
        }
        for item in items {
            match item {
                Item::Enum(enumeration) if Self::lint_checks_inside(&enumeration.attrs) => {
                    self.neighbors(&enumeration.variants);
                }
                Item::Impl(implementation) => self.neighbors(&implementation.items),
                Item::Mod(module) => {
                    if let Some((_, items)) = &module.content {
                        self.items(items);
                    }
                }
                Item::Struct(structure) if Self::lint_checks_inside(&structure.attrs) => {
                    self.neighbors(&structure.fields);
                }
                Item::Trait(definition) => self.neighbors(&definition.items),
                _ => {}
            }
        }
    }

    fn lint_checks_inside(attrs: &[Attribute]) -> bool {
        !attrs.iter().any(|attr| {
            attr.path().is_ident("repr")
                || attr.path().is_ident("expect")
                    && attr.meta.require_list().is_ok_and(|list| {
                        list.tokens
                            .to_string()
                            .contains("arbitrary_source_item_ordering")
                    })
        })
    }

    fn neighbors<'n, T: Spanned + 'n>(&mut self, nodes: impl IntoIterator<Item = &'n T>) {
        let nodes: Vec<&T> = nodes.into_iter().collect();
        let text = self.text;
        self.list.extend(
            nodes
                .windows(2)
                .map(|pair| Swap::new(text, pair[0], pair[1])),
        );
    }

    fn of(text: &'a str) -> Vec<Swap> {
        let file = syn::parse_file(text).expect("src/lib.rs parses");
        let mut swaps = Self {
            list: Vec::new(),
            text,
        };
        swaps.items(&file.items);

        swaps.list
    }
}

impl Drop for Example {
    fn drop(&mut self) {
        if let Err(error) = fs::write(&self.lib, &self.sorted) {
            eprintln!("cannot restore {}: {error}", self.lib.display());
        }
    }
}

#[test]
fn each_swap_of_two_neighbors_fails_a_check() {
    let example = Example::new();
    let start = example.checks(&["--all-targets"]);
    assert!(
        !start.complain() && start.other.is_empty(),
        "src/lib.rs must pass clippy and rustfmt, also after a killed run of this test: {start:#?}"
    );

    let swaps = Swaps::of(&example.sorted);
    assert!(!swaps.is_empty(), "src/lib.rs has no neighbors to swap");

    let mut broken = Vec::new();
    let mut missed = Vec::new();
    for swap in &swaps {
        let reordered = swap.apply(&example.sorted);
        assert_ne!(reordered, example.sorted, "{}", swap.label);
        example.write(&reordered);
        let found = example.checks(&["--lib", "--", "--test"]);
        if !found.other.is_empty() {
            broken.push(&swap.label);
        } else if !found.complain() {
            missed.push(&swap.label);
        }
    }
    assert!(
        broken.is_empty() && missed.is_empty(),
        "{} swaps. These break the build: {broken:#?}. No check finds these: {missed:#?}",
        swaps.len()
    );
}
