//! Input hashes: SHA-256 over a check's sorted inputs, the digest its list line names, its
//! family's commands, the toolchain version and, for a check that is not portable, the operating
//! system.
//!
//! Two trees that give a check the same hash must give it the same result, so the hash covers
//! everything the check reads. Git already stores a content hash for every file and directory,
//! so each input contributes its path and git object ID rather than its contents. Every field is
//! written with its length in front, so no two different sets of parts can run together into
//! the same bytes.

use std::fmt::Write as _;

use sha2::{Digest, Sha256};

use crate::config::Os;
use crate::ids::{InputHash, Oid};
use crate::manifest::{Family, InputPattern, Manifest, Platforms};

/// Written first, so that a change to the layout below gives every check a new hash.
const LAYOUT: &str = "ignite input hash 2";

/// Everything that goes into one check's input hash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HashParts<'a> {
    /// Each input path with its git blob or tree ID.
    pub inputs: &'a [(String, Oid)],
    /// An input of the check's own that no file holds, which its family's `list` command
    /// computes and prints as `digest`: such as the commit subjects a commit check reads, or an
    /// oracle scenario's exported input.
    pub digest: Option<&'a str>,
    /// The family's `list` and `run` commands and its products' build commands.
    pub commands: &'a [String],
    pub toolchain: &'a str,
    /// `None` for a check with `platforms = "any"`.
    pub platform: Option<Os>,
}

/// The input hash of one check. The order of `inputs` does not matter; the order of `commands`
/// does, because [`commands`] gives them in a fixed order.
pub fn input_hash(parts: &HashParts<'_>) -> InputHash {
    HashedInputs::new(parts.inputs).finish(parts)
}

/// SHA-256 of `parts` in order, as hex. Each part is written with its length in front, so no two
/// lists of parts run together into the same bytes.
pub fn text_hash(parts: &[&str]) -> InputHash {
    let mut hasher = Sha256::new();
    for part in parts {
        field(&mut hasher, part);
    }
    finish(hasher)
}

/// An input hash after its inputs and before everything else. Thousands of checks can share one
/// list of inputs and differ only in their digests, so the list is hashed once for all of them.
#[derive(Clone)]
pub struct HashedInputs(Sha256);

impl HashedInputs {
    /// `inputs` is read twice when it is sorted, and copied when it is not.
    pub fn new<'a>(inputs: impl IntoIterator<Item = &'a (String, Oid)> + Clone) -> Self {
        let mut last = None;
        let mut entries = 0;
        let ascending = inputs.clone().into_iter().all(|input| {
            entries += 1;
            last.replace(input).is_none_or(|before| before < input)
        });
        if ascending {
            return Self::of_ascending(entries, inputs.into_iter());
        }
        let mut inputs: Vec<&(String, Oid)> = inputs.into_iter().collect();
        inputs.sort();
        inputs.dedup();
        Self::of_ascending(inputs.len(), inputs.into_iter())
    }

    fn of_ascending<'a>(entries: usize, inputs: impl Iterator<Item = &'a (String, Oid)>) -> Self {
        let mut hasher = Sha256::new();
        field(&mut hasher, LAYOUT);
        count(&mut hasher, entries);
        for (path, oid) in inputs {
            field(&mut hasher, path);
            field(&mut hasher, oid.as_str());
        }
        Self(hasher)
    }

    /// The input hash of `parts`, whose `inputs` are the ones this was made from.
    pub fn finish(&self, parts: &HashParts<'_>) -> InputHash {
        let mut hasher = self.0.clone();
        match parts.digest {
            Some(digest) => {
                count(&mut hasher, 1);
                field(&mut hasher, digest);
            }
            None => count(&mut hasher, 0),
        }
        count(&mut hasher, parts.commands.len());
        for command in parts.commands {
            field(&mut hasher, command);
        }
        field(&mut hasher, parts.toolchain);
        field(&mut hasher, parts.platform.map_or("", Os::as_str));
        finish(hasher)
    }
}

/// The exact inventory of a listing, including names, uncommitted bytes and file boundaries.
/// A missing file leaves the listing without a reusable key.
pub fn listing_contents(
    paths: &std::collections::BTreeSet<&str>,
    mut read: impl FnMut(&str) -> Option<Vec<u8>>,
) -> Option<InputHash> {
    let mut hasher = Sha256::new();
    field(&mut hasher, "ignite listing files 1");
    count(&mut hasher, paths.len());
    for path in paths {
        let bytes = read(path)?;
        field(&mut hasher, path);
        count(&mut hasher, bytes.len());
        hasher.update(bytes);
    }
    Some(finish(hasher))
}

/// Bind the inventory to the listing settings and scope. A package can inherit a shared
/// inventory in addition to the files under its own directory.
pub fn listing_key(
    base: &InputHash,
    settings: &str,
    package: &str,
    shared: Option<&InputHash>,
    own: Option<&InputHash>,
) -> InputHash {
    let mut hasher = Sha256::new();
    field(&mut hasher, "ignite declared listing 1");
    field(&mut hasher, base.as_str());
    field(&mut hasher, settings);
    field(&mut hasher, package);
    field(&mut hasher, shared.map_or("", InputHash::as_str));
    field(&mut hasher, own.map_or("", InputHash::as_str));
    finish(hasher)
}

fn finish(hasher: Sha256) -> InputHash {
    let hex = hasher
        .finalize()
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        });
    InputHash::new(hex).unwrap_or_else(|_| unreachable!("SHA-256 gives 64 hex digits"))
}

/// The operating system a check's hash names: none for a family whose checks pass anywhere,
/// and the machine's own otherwise.
pub fn platform(platforms: &Platforms, os: Os) -> Option<Os> {
    if platforms.is_any() { None } else { Some(os) }
}

/// The commands a family's hash covers, in a fixed order: `list`, `run`, then the build
/// command of each product it needs, in the order of `needs`.
pub fn commands(family: &Family, manifest: &Manifest) -> Vec<String> {
    let mut commands: Vec<String> = [&family.list, &family.run]
        .into_iter()
        .flatten()
        .cloned()
        .collect();
    commands.extend(
        family
            .needs
            .iter()
            .filter_map(|name| manifest.products.get(name))
            .map(|product| product.build.clone()),
    );
    commands
}

/// The input patterns a family's hash covers: its own, then those of each product it needs, so
/// that a change to what a product is built from (a lock file, say) changes the hash of every
/// check that needs it, not only the build command's text.
pub fn input_patterns(family: &Family, manifest: &Manifest) -> Vec<InputPattern> {
    let mut patterns = family.inputs.clone();
    patterns.extend(product_patterns(family, manifest));
    patterns
}

/// The input patterns a family inherits from the products it needs, in the order of `needs`.
/// A check whose `digest` is computed from the family's `digest_inputs` hashes these without
/// the files `digest_inputs` names (see `Family::digest_inputs`).
pub fn product_patterns(family: &Family, manifest: &Manifest) -> Vec<InputPattern> {
    family
        .needs
        .iter()
        .filter_map(|n| manifest.products.get(n))
        .flat_map(|product| product.inputs.iter().cloned())
        .collect()
}

fn count(hasher: &mut Sha256, n: usize) {
    hasher.update((n as u64).to_le_bytes());
}

fn field(hasher: &mut Sha256, text: &str) {
    count(hasher, text.len());
    hasher.update(text.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::AnyPlatform;

    fn oid(c: char) -> Oid {
        Oid::new(c.to_string().repeat(40)).unwrap()
    }

    fn hash(inputs: &[(&str, char)], platform: Option<Os>) -> InputHash {
        let inputs: Vec<(String, Oid)> = inputs
            .iter()
            .map(|(p, c)| ((*p).to_owned(), oid(*c)))
            .collect();
        let commands = ["cargo nextest run".to_owned()];
        input_hash(&HashParts {
            inputs: &inputs,
            digest: None,
            commands: &commands,
            toolchain: "1.93.0",
            platform,
        })
    }

    #[test]
    fn the_order_of_inputs_does_not_matter() {
        assert_eq!(
            hash(&[("a", '1'), ("b", '2')], None),
            hash(&[("b", '2'), ("a", '1')], None)
        );
    }

    #[test]
    fn a_changed_object_id_changes_the_hash() {
        let base = hash(&[("a", '1'), ("b", '2')], None);
        assert_ne!(base, hash(&[("a", '1'), ("b", '3')], None));
        assert_ne!(base, hash(&[("a", '4'), ("b", '2')], None));
    }

    #[test]
    fn fields_cannot_run_together() {
        assert_ne!(hash(&[("ab", '1')], None), hash(&[("a", '1')], None));
        let inputs = [("a".to_owned(), oid('1'))];
        let split = |commands: &[&str]| {
            let commands: Vec<String> = commands.iter().map(|c| (*c).to_owned()).collect();
            input_hash(&HashParts {
                inputs: &inputs,
                digest: None,
                commands: &commands,
                toolchain: "t",
                platform: None,
            })
        };
        assert_ne!(split(&["a b"]), split(&["a", "b"]));
        assert_ne!(split(&["a"]), split(&["b"]));
    }

    #[test]
    fn the_digest_enters_the_hash_and_an_empty_one_is_not_none() {
        let inputs = [("a".to_owned(), oid('1'))];
        let with = |digest: Option<&str>| {
            input_hash(&HashParts {
                inputs: &inputs,
                digest,
                commands: &[],
                toolchain: "t",
                platform: None,
            })
        };
        assert_eq!(with(Some("d1")), with(Some("d1")));
        assert_ne!(with(Some("d1")), with(Some("d2")));
        assert_ne!(with(None), with(Some("")));
    }

    #[test]
    fn the_platform_enters_only_for_a_family_that_is_not_portable() {
        let any = Platforms::Any(AnyPlatform::Any);
        let each = Platforms::Each(vec![Os::Macos]);
        assert_eq!(platform(&any, Os::Macos), None);
        assert_eq!(platform(&each, Os::Macos), Some(Os::Macos));
        let inputs = [("a", '1')];
        assert_eq!(
            hash(&inputs, platform(&any, Os::Macos)),
            hash(&inputs, None)
        );
        assert_ne!(
            hash(&inputs, platform(&any, Os::Macos)),
            hash(&inputs, platform(&each, Os::Macos))
        );
    }

    #[test]
    fn a_family_covers_the_inputs_of_the_products_it_needs() {
        let text = r#"
[family.f]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["a"]
list = "list"
run = "run {checks}"
inputs = ["x"]

[product.a]
build = "build a"
inputs = ["lock.json", "crate:p"]
outputs = ["out"]
"#;
        let manifest = Manifest::from_files(&[("f.toml".into(), text.to_owned())]).unwrap();
        let family = &manifest.families["f"].family;
        assert_eq!(
            input_patterns(family, &manifest),
            [
                InputPattern::Path("x".into()),
                InputPattern::Path("lock.json".into()),
                InputPattern::Crate("p".into())
            ]
        );
    }

    #[test]
    fn commands_follow_list_run_then_needs() {
        let text = r#"
[family.f]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["b", "a"]
list = "list"
run = "run {checks}"
inputs = ["x"]

[product.a]
build = "build a"
inputs = ["x"]
outputs = ["out"]

[product.b]
build = "build b"
inputs = ["x"]
outputs = ["out"]
"#;
        let manifest = Manifest::from_files(&[("f.toml".into(), text.to_owned())]).unwrap();
        let family = &manifest.families["f"].family;
        assert_eq!(
            commands(family, &manifest),
            ["list", "run {checks}", "build b", "build a"]
        );
    }
}
