//! Embeds the skill `skills/patterned/` and the rule `rules/patterned.md` into the binary, and checks each item file of the library. The source is `.claude/` of the repository, or its copy `embedded/` in the package for crates.io.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

use patterned_format::{Config, Library, SkillPath};
use walkdir::WalkDir;

/// The index of the skill folder, which `sync` generates and the binary does not embed.
const INDEX: &str = "index.md";
/// The name of a `Cargo.toml` in `embedded/`. Cargo leaves each folder with a `Cargo.toml` out of a package.
const MANIFEST: &str = "Cargo.toml.embedded";

/// A file of the skill, with its path relative to the skill folder in a project, and its path relative to the skill folder of the source.
struct File {
    bytes: Vec<u8>,
    path: PathBuf,
    source: PathBuf,
}

/// The files of the skill source that `SkillPath` ships, the folders that Cargo watches for new files, and the path of the rule.
struct Source {
    files: Vec<File>,
    folder: PathBuf,
    folders: Vec<PathBuf>,
    rule: PathBuf,
}

impl Source {
    /// Checks the library, which must hold an item.
    fn check(&self) -> Result<(), String> {
        let files: Vec<(&Path, &[u8])> = self
            .files
            .iter()
            .map(|file| (file.path.as_path(), file.bytes.as_slice()))
            .collect();

        let library = Library::parse(&files)
            .map_err(|error| format!("{}: {error}", self.folder.display()))?;

        if library.items().is_empty() {
            return Err(format!(
                "{}: the library has no item",
                self.folder.display()
            ));
        }

        Ok(())
    }

    /// The Rust code of the constants `FILES`, each path with the bytes of its file, and `RULE`.
    fn code(&self) -> String {
        let mut code = String::from("const FILES: &[(&str, &[u8])] = &[\n");

        for File { path, source, .. } in &self.files {
            let relative: Vec<_> = path.iter().map(|part| part.to_string_lossy()).collect();
            let absolute = self.folder.join(source);

            let _ = writeln!(
                code,
                "    ({:?}, include_bytes!({:?})),",
                relative.join("/"),
                absolute.to_string_lossy(),
            );
        }

        code.push_str("];\n");
        let _ = writeln!(
            code,
            "const RULE: &str = include_str!({:?});",
            self.rule.to_string_lossy(),
        );

        code
    }

    /// Reads the skill in the folder `root`, which also holds the rule.
    fn read(root: &Path) -> io::Result<Self> {
        let folder = root.join("skills/patterned");
        let mut files = Vec::new();
        let mut folders = Vec::new();
        let mut skipped = Vec::new();

        let entries = WalkDir::new(&folder)
            .follow_links(true)
            .into_iter()
            .filter_entry(|entry| {
                let path = Self::relative(&folder, entry.path());
                let shipped = SkillPath::new(path).is_shipped() && path != Path::new(INDEX);
                if !shipped && entry.file_type().is_dir() {
                    skipped.push(path.to_owned());
                }
                shipped
            });

        for entry in entries {
            // NOTE: The `Display` of a walkdir error leaves out the error of the OS, and `io_error` keeps it.
            let entry = entry.map_err(|error| match error.io_error() {
                Some(io) => io::Error::new(
                    io.kind(),
                    format!("{}: {io}", error.path().unwrap_or(&folder).display()),
                ),
                None => io::Error::other(error.to_string()),
            })?;
            let path = Self::relative(&folder, entry.path()).to_owned();
            if entry.file_type().is_dir() {
                // NOTE: The walk of `sync` follows no link, so it sees a link to a folder as one stale file.
                if entry.path_is_symlink() {
                    return Err(io::Error::other(format!(
                        "{}: a link to a folder, but the skill can link only files",
                        path.display()
                    )));
                }
                folders.push(path);
                continue;
            }

            let bytes = fs::read(entry.path()).map_err(|error| {
                io::Error::new(error.kind(), format!("{}: {error}", path.display()))
            })?;
            let source = path.clone();
            let path = if path.ends_with(MANIFEST) {
                path.with_file_name("Cargo.toml")
            } else {
                path
            };
            files.push(File {
                bytes,
                path,
                source,
            });
        }

        files.sort_by(|a, b| a.path.cmp(&b.path));

        // NOTE: Cargo watches a folder together with each file below it, so a folder above a skipped folder, for example above the build output `target` of the examples, stays unwatched. A new file directly in such a folder needs a change of another file of the skill before the build embeds it.
        folders.retain(|folder| !skipped.iter().any(|skipped| skipped.starts_with(folder)));

        Ok(Self {
            files,
            folder,
            folders,
            rule: root.join("rules/patterned.md"),
        })
    }

    /// The path `path` relative to the skill folder `folder`.
    fn relative<'a>(folder: &Path, path: &'a Path) -> &'a Path {
        path.strip_prefix(folder).unwrap_or(path)
    }

    /// Each path that Cargo watches: the rule, each file, and each folder without a skipped folder below it.
    fn watched(&self) -> impl Iterator<Item = PathBuf> {
        let files = self.files.iter().map(|file| &file.source);
        files
            .chain(&self.folders)
            .map(|path| self.folder.join(path))
            .chain([self.rule.clone()])
    }
}

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("set by Cargo"));
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("set by Cargo"));

    let repository = manifest.join("../.claude");
    let selection = Path::new("skills/patterned/examples-rust").join(Config::FILE);
    let root = if repository.join(selection).is_file() {
        repository
    } else {
        manifest.join("embedded")
    };

    let source = match Source::read(&root) {
        Ok(source) => source,
        Err(error) => {
            println!("cargo::rerun-if-changed={}", root.display());
            println!("cargo::error=read the skill source: {error}");
            return;
        }
    };

    for path in source.watched() {
        println!("cargo::rerun-if-changed={}", path.display());
    }

    if let Err(error) = source.check() {
        println!("cargo::error={error}");
        return;
    }

    fs::write(out.join("patterned_source.rs"), source.code()).expect("OUT_DIR is writable");
}
