//! Which recordings the full pack holds, the one an empty selection builds.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::corpus;

/// The directory of the conventions files, `<kind>.json`, whose entries name recordings.
const CONVENTIONS: &str = "data/client/conventions";

/// The conventions files, as paths from the root of a checkout, in name order.
fn convention_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let fail = |error: std::io::Error| format!("{CONVENTIONS}: {error}");
    let mut files = Vec::new();
    for entry in fs::read_dir(root.join(CONVENTIONS)).map_err(fail)? {
        let name = PathBuf::from(entry.map_err(fail)?.file_name());
        if name
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            files.push(Path::new(CONVENTIONS).join(name));
        }
    }
    files.sort();
    Ok(files)
}

/// The files that say which recordings the full pack holds: the corpus list and the
/// conventions files. A change to one builds a new pack.
pub(crate) fn files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = vec![PathBuf::from(corpus::PATH)];
    files.extend(convention_files(root)?);
    Ok(files)
}

/// The recordings of the full pack: the default corpus, and every recording that a conventions
/// file names. A card that the corpus list leaves out, such as one marked `// Provisional`,
/// can still have a recording that a convention names.
///
/// # Errors
///
/// When the list or a conventions file cannot be read.
pub fn names(root: &Path) -> Result<BTreeSet<String>, String> {
    let mut selected = corpus::names(root)?;
    for file in convention_files(root)? {
        let fail = |error: String| format!("{}: {error}", file.display());
        let text = fs::read_to_string(root.join(&file)).map_err(|error| fail(error.to_string()))?;
        let value: Value = serde_json::from_str(&text).map_err(|error| fail(error.to_string()))?;
        let entries = value["entries"]
            .as_object()
            .ok_or_else(|| fail("has no entries object".to_owned()))?;
        selected.extend(
            entries
                .values()
                .filter_map(|entry| entry["recording"].as_str().map(str::to_owned)),
        );
    }
    Ok(selected)
}

#[doc(hidden)]
pub mod internal_tests {
    use super::{BTreeSet, corpus, files, fs, names};
    use crate::pack;

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    pub fn a_recording_named_only_by_a_convention_is_in_the_full_pack() {
        let root = std::env::temp_dir().join(format!("vellum-full-pack-{}", std::process::id()));
        let conventions = root.join("data/client/conventions");
        fs::create_dir_all(&conventions).unwrap();
        fs::write(root.join("data/client/corpus.txt"), "listed/one\n").unwrap();
        let settled = conventions.join("settled.json");
        let hash = |text: &str| {
            fs::write(&settled, text).unwrap();
            let selected = files(&root).unwrap();
            pack::sources::selection_hash(&root, &selected, &[]).unwrap()
        };
        let before = hash(r#"{"entries": {"A": {"recording": "only/named"}, "B": {"open": "x"}}}"#);
        assert_eq!(corpus::names(&root).unwrap(), set(&["listed/one"]));
        assert_eq!(
            names(&root).unwrap(),
            set(&["listed/one", "only/named"])
        );
        assert_ne!(before, hash(r#"{"entries": {}}"#));
        fs::remove_dir_all(&root).unwrap();
    }
}
