//! Names and unambiguous signatures of confirmed deletions. The body
//! digest excludes a Rust function's name so renaming does not reset it.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

#[derive(Default, Debug, Serialize, Deserialize)]
pub struct Page {
    pub names: BTreeSet<String>,
    pub signatures: BTreeSet<String>,
    pub next: Option<String>,
}

pub fn hash(value: &str) -> String {
    format!("{:x}", Sha256::digest(value.as_bytes()))
}

/// Empty values and broad input globs shared by many tests say nothing
/// about a check's identity. Emit only a digest or a concrete location.
pub fn signatures(location: Option<&str>, digest: Option<&str>, inputs: &[String]) -> Vec<String> {
    let mut keys = Vec::new();
    if let Some(place) = location.filter(|s| !s.is_empty()) {
        keys.push(format!("source:{place}"));
    }
    if let Some(d) = digest.filter(|s| !s.is_empty()) {
        keys.push(format!("digest:{}", hash(d)));
    }
    if let [path] = inputs
        && !path.is_empty()
        && !path.contains(['*', '?', '['])
    {
        keys.push(format!("file:{}", hash(path)));
    }
    keys
}
