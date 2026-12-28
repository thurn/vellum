//! Cargo.lock records the resolved edges that --no-deps metadata omits.
//! A double slash cannot occur in a Git path. Keeping the lock as an ancestor
//! lets an explicit file or directory input subsume every package projection.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use super::{LOCK_FILE, Package, join};
use crate::hash::text_hash;
use crate::ids::{Commit, Oid};
use crate::traits::{Error, Git, Result};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lock {
    version: u32,
    package: Vec<Entry>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    name: String,
    version: String,
    source: Option<String>,
    checksum: Option<String>,
    #[serde(default)]
    dependencies: Vec<String>,
}

type Roots = BTreeMap<String, Oid>;

/// Resolve Cargo's shortest unique name, name/version or name/version/source.
/// Hash canonical edges so adding a second, unused version need not change
/// the first one's callers just because Cargo now spells out its version.
fn parse(text: &str) -> Option<Roots> {
    let Lock { version, package } = toml::from_str(text).ok()?;
    if !matches!(version, 3 | 4) {
        return None;
    }
    let mut aliases = HashMap::new();
    let mut roots = BTreeMap::new();
    let mut identities = Vec::new();
    for (i, entry) in package.iter().enumerate() {
        if entry.name.is_empty() || entry.version.is_empty() {
            return None;
        }
        let pair = format!("{} {}", entry.name, entry.version);
        let mut names = vec![entry.name.clone(), pair.clone()];
        if let Some(source) = &entry.source {
            names.push(format!("{pair} ({source})"));
        } else if roots.insert(entry.name.clone(), i).is_some() {
            return None;
        }
        identities.push(names.last()?.clone());
        for name in names {
            aliases
                .entry(name)
                .and_modify(|slot| *slot = None)
                .or_insert(Some(i));
        }
    }
    if identities.iter().collect::<BTreeSet<_>>().len() != package.len() {
        return None;
    }
    let mut nodes = Vec::new();
    for mut entry in package {
        let mut edges = Vec::new();
        for dep in &mut entry.dependencies {
            let target = (*aliases.get(dep)?)?;
            edges.push(target);
            dep.clone_from(&identities[target]);
        }
        entry.dependencies.sort();
        let hash = text_hash(&[&serde_json::to_string(&entry).ok()?]);
        nodes.push((hash, edges));
    }
    let mut result = Roots::new();
    for (name, root) in roots {
        let mut todo = vec![root];
        let mut seen = BTreeSet::new();
        while let Some(i) = todo.pop() {
            let (hash, edges) = &nodes[i];
            if seen.insert(hash.as_str()) {
                todo.extend(edges);
            }
        }
        let mut parts = vec![if version == 4 { "lock-v4" } else { "lock-v3" }];
        parts.extend(seen);
        result.insert(name, Oid::new(text_hash(&parts).to_string()).ok()?);
    }
    Some(result)
}

/// Listings and products read the same few locks repeatedly. Cache only
/// exact contents, never a checkout path or a revision's assumed state.
fn snapshot(text: &str) -> Option<Arc<Roots>> {
    static CACHE: Mutex<Vec<(String, Arc<Roots>)>> = Mutex::new(Vec::new());
    let mut cache = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, roots)) = cache.iter().find(|(known, _)| known == text) {
        return Some(Arc::clone(roots));
    }
    let roots = Arc::new(parse(text)?);
    if cache.len() == 8 {
        cache.remove(0);
    }
    cache.push((text.to_owned(), Arc::clone(&roots)));
    Some(roots)
}

pub fn lock_input(package: &Package) -> String {
    format!("{}//{}", join(&package.workspace, LOCK_FILE), package.name)
}

pub fn lock_file(input: &str) -> Option<&str> {
    let (file, _) = input.split_once("//")?;
    is_lock(file).then_some(file)
}

pub fn is_lock(file: &str) -> bool {
    file.rsplit('/').next() == Some(LOCK_FILE)
}

/// A package is exempt from a lock edit only with positive evidence from
/// both revisions. A missing file, deleted root or broken edge proves nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnchangedLocks(BTreeSet<String>);

impl UnchangedLocks {
    pub fn compare(&mut self, file: &str, before: &str, after: &str) {
        if let (Some(old), Some(new)) = (snapshot(before), snapshot(after)) {
            for (name, id) in old.iter() {
                if new.get(name) == Some(id) {
                    self.0.insert(format!("{file}//{name}"));
                }
            }
        }
    }

    pub fn contains(&self, input: &str) -> bool {
        self.0.contains(input)
    }
}

pub fn object_ids(git: &dyn Git, tree: &Path, paths: &[String]) -> Result<Vec<(String, Oid)>> {
    ids(git, tree, paths, None)
}

pub fn object_ids_at(
    git: &dyn Git,
    tree: &Path,
    paths: &[String],
    base: &Commit,
) -> Result<Vec<(String, Oid)>> {
    ids(git, tree, paths, Some(base))
}

fn ids(
    git: &dyn Git,
    tree: &Path,
    paths: &[String],
    base: Option<&Commit>,
) -> Result<Vec<(String, Oid)>> {
    let mut locks = BTreeMap::new();
    for path in paths {
        if let Some(file) = lock_file(path) {
            locks.entry(file).or_insert_with(Vec::new).push(path);
        }
    }
    let read = |files: &[String]| match base {
        None => git.object_ids(tree, files),
        Some(commit) => git.object_ids_at(tree, commit, files),
    };
    if locks.is_empty() {
        let mut ids = read(paths)?;
        ids.sort();
        return Ok(ids);
    }
    let files: Vec<_> = paths
        .iter()
        .filter(|p| lock_file(p).is_none())
        .cloned()
        .chain(locks.keys().map(|s| (*s).to_owned()))
        .collect();
    let mut ids = read(&files)?;
    ids.sort();
    ids.dedup();
    for (file, inputs) in locks {
        let at = ids
            .iter()
            .position(|(p, _)| p == file)
            .ok_or_else(|| Error::NotFound(file.to_owned()))?;
        let full = ids[at].1.clone();
        if !paths.iter().any(|p| p == file) {
            ids.swap_remove(at);
        }
        let text = match base {
            Some(commit) => git.read_file(commit, file)?,
            None => git.worktree_file(tree, file)?,
        };
        let roots = text.as_deref().and_then(snapshot);
        for input in inputs {
            let name = &input[file.len() + 2..];
            let id = roots.as_ref().and_then(|r| r.get(name)).unwrap_or(&full);
            ids.push((input.clone(), id.clone()));
        }
    }
    ids.sort();
    Ok(ids)
}
