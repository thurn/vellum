//! Reads Fluent source and writes typed Rust constructors for core and module build scripts.

mod fingerprint;
mod generate;
mod module;
pub mod scan;

use std::path::{Path, PathBuf};

pub use fingerprint::mode_fingerprints;
pub use module::module_source;

/// Generate the core enums and constructors from the workspace's English Fluent files.
pub fn core_crate() {
    let words = manifest_dir().join("../../../data/words/en-US");
    println!("cargo:rerun-if-changed={}", words.display());
    write_source("messages.rs", core_source(&words));
}

/// Generate module-local constructors. Each role crate reads its own module's words.
pub fn module_crate() {
    let manifest = manifest_dir();
    let root = manifest
        .parent()
        .expect("the role crate's module directory");
    let id = root
        .file_name()
        .and_then(|name| name.to_str())
        .expect("the module id is its directory name");
    let words = root.join("words");
    println!("cargo:rerun-if-changed={}", words.display());
    write_source("words.rs", module_source(id, &words));
}

/// Generate the same source as the core build script from an English Fluent directory.
pub fn core_source(words: &Path) -> Result<String, String> {
    let locale = read_locale(words)?;
    let constructors = scan::constructors(&locale.messages)?;
    let mut arg_names: Vec<String> = locale
        .messages
        .iter()
        .filter(|message| !message.id.starts_with('-'))
        .flat_map(|message| {
            message
                .value
                .iter()
                .chain(message.attributes.iter().map(|(_, pattern)| pattern))
        })
        .flat_map(|pattern| pattern.vars.iter().cloned())
        .collect();
    arg_names.sort();
    arg_names.dedup();
    generate::rust(&locale.files, &constructors, &arg_names)
}

fn manifest_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("Cargo sets CARGO_MANIFEST_DIR"))
}

fn write_source(filename: &str, source: Result<String, String>) {
    let out =
        PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR")).join(filename);
    let source = source.unwrap_or_else(|error| panic!("{error}"));
    std::fs::write(&out, source).unwrap_or_else(|error| panic!("{}: {error}", out.display()));
}

struct Locale {
    files: Vec<String>,
    messages: Vec<scan::Message>,
}

fn entries(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let error = |error| format!("{}: {error}", folder.display());
    let mut paths = std::fs::read_dir(folder)
        .map_err(error)?
        .map(|entry| entry.map(|entry| entry.path()).map_err(error))
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    Ok(paths)
}

fn read_locale(folder: &Path) -> Result<Locale, String> {
    let mut locale = Locale {
        files: Vec::new(),
        messages: Vec::new(),
    };
    for path in entries(folder)? {
        if path.extension().is_some_and(|ext| ext == "ftl") {
            let text = std::fs::read_to_string(&path)
                .map_err(|error| format!("{}: {error}", path.display()))?;
            locale
                .messages
                .extend(scan::scan(&path.display().to_string(), &text)?);
            locale.files.push(
                path.file_name()
                    .expect("a file name")
                    .to_string_lossy()
                    .into_owned(),
            );
        }
    }
    Ok(locale)
}
