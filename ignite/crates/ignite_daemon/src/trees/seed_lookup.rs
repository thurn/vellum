//! Finds cloud build packs by checking nearby commits and the mirror's recent publications.

use std::collections::HashSet;
use std::path::Path;
use std::process::{Command, Stdio};

use ignite_core::ids::Commit;
use ignite_git::refs;

/// How many first-parent ancestors of the leased commit are tried for a pack after the commit
/// itself: the fleet machine packs the `staging` tip about every 10 minutes, so a pack this many
/// commits back still leaves little to build.
pub(super) const ANCESTORS: usize = 30;

/// A pack the mirror holds.
#[derive(Debug)]
pub(super) struct Found {
    pub(super) commit: Commit,
    /// How many first-parent commits before the commit searched from it is.
    pub(super) behind: usize,
    /// Each part's object name and size, in order.
    pub(super) parts: Vec<(String, u64)>,
}

/// The default build pack kind.
pub(super) const DEFAULT_KIND: &str = "cloud-target";

/// The pack name of `commit` for `kind`.
pub(super) fn name_for(kind: &str, commit: &Commit) -> String {
    format!("{kind}-{commit}.tar.zst")
}

/// The pack name of `commit`.
#[cfg(test)]
pub(super) fn name(commit: &Commit) -> String {
    name_for(DEFAULT_KIND, commit)
}

/// The mirror's optional recent-pack index name for `kind`.
pub(super) fn recent_for(kind: &str) -> String {
    format!("{kind}-recent-v1.txt")
}

/// Reads one address of the mirror, `None` when it has nothing there: [`fetch`] in the daemon,
/// a fake mirror in a test.
pub(super) type Fetch<'a> = dyn Fn(&str) -> Option<String> + 'a;

/// The pack of `from` or of its nearest first-parent ancestor, at most [`ANCESTORS`] back, that
/// the mirror at `url` holds for `kind`. The search stops before `until`, so a pack found is newer
/// than it.
pub(super) fn find_kind(
    url: &str,
    checkout: &Path,
    kind: &str,
    from: &Commit,
    until: Option<&Commit>,
    fetch: &Fetch<'_>,
) -> Result<Option<Found>, String> {
    let commits = refs::first_parents(checkout, from, ANCESTORS + 1).map_err(|e| e.to_string())?;
    for (behind, commit) in commits.into_iter().enumerate() {
        if Some(&commit) == until {
            break;
        }
        if let Some(found) = read_pack(url, kind, commit, behind, fetch)? {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

/// The pack of `from` or of its nearest first-parent ancestor, at most [`ANCESTORS`] back, that
/// the mirror at `url` holds. The search stops before `until`, so a pack found is newer than it.
pub(super) fn find(
    url: &str,
    checkout: &Path,
    from: &Commit,
    until: Option<&Commit>,
    fetch: &Fetch<'_>,
) -> Result<Option<Found>, String> {
    find_kind(url, checkout, DEFAULT_KIND, from, until, fetch)
}

/// The mirror's optional list of recent target packs, with one full commit hash per line.
#[cfg(test)]
pub(super) const RECENT: &str = "cloud-target-recent-v1.txt";

/// Keep the checkout walk and the number of individual pack lookups bounded independently.
const HISTORY: usize = 1024;
const RECENT_PACKS: usize = 16;

/// Packs of `kind` beyond the nearby search window, ordered by their distance along `from`'s
/// first parents. The published list is only a hint. Missing entries and invalid part lists are
/// skipped, and entries off the first-parent line never trigger a pack request.
pub(super) fn recent_kind<'a>(
    url: &'a str,
    checkout: &Path,
    kind: &'a str,
    from: &Commit,
    until: Option<&Commit>,
    fetch: &'a Fetch<'a>,
) -> impl Iterator<Item = Found> + 'a {
    let mut commits = refs::first_parents(checkout, from, HISTORY + 1).unwrap_or_default();
    if let Some(stop) = commits.iter().position(|commit| Some(commit) == until) {
        commits.truncate(stop);
    }
    let published = if commits.len() > ANCESTORS + 1 {
        listed(url, kind, fetch)
    } else {
        HashSet::new()
    };
    commits
        .into_iter()
        .enumerate()
        .skip(ANCESTORS + 1)
        .filter_map(move |(behind, commit)| {
            if !published.contains(&commit) {
                return None;
            }
            read_pack(url, kind, commit, behind, fetch).ok().flatten()
        })
}

/// Packs beyond the nearby search window, ordered by their distance along `from`'s first
/// parents. The published list is only a hint. Missing entries and invalid part lists are
/// skipped, and entries off the first-parent line never trigger a pack request.
pub(super) fn recent<'a>(
    url: &'a str,
    checkout: &Path,
    from: &Commit,
    until: Option<&Commit>,
    fetch: &'a Fetch<'a>,
) -> impl Iterator<Item = Found> + 'a {
    recent_kind(url, checkout, DEFAULT_KIND, from, until, fetch)
}

/// The commits of the packs that the mirror's list names for `kind`, or none when it has no list.
fn listed(url: &str, kind: &str, fetch: &Fetch<'_>) -> HashSet<Commit> {
    let index = recent_for(kind);
    fetch(&format!("{url}/{index}"))
        .unwrap_or_default()
        .lines()
        .take(RECENT_PACKS)
        .filter_map(|line| Commit::new(line).ok())
        .collect()
}

/// The nearest pack of `kind` that is newer than the pack of `until`, among `from` and its
/// first-parent ancestors, for a tree that already builds from the pack of `until`.
pub(super) fn newer_kind(
    url: &str,
    checkout: &Path,
    kind: &str,
    from: &Commit,
    until: &Commit,
    fetch: &Fetch<'_>,
) -> Result<Option<Found>, String> {
    let published = listed(url, kind, fetch);
    if published.is_empty() {
        return find_kind(url, checkout, kind, from, Some(until), fetch);
    }
    let commits = refs::first_parents(checkout, from, HISTORY + 1).map_err(|e| e.to_string())?;
    Ok(commits
        .into_iter()
        .enumerate()
        .take_while(|(_, commit)| commit != until)
        .filter(|(_, commit)| published.contains(commit))
        .find_map(|(behind, commit)| read_pack(url, kind, commit, behind, fetch).ok().flatten()))
}

/// The nearest pack that is newer than the pack of `until`, among `from` and its first-parent
/// ancestors, for a tree that already builds from the pack of `until`.
///
/// The publisher adds each pack to the mirror's list once it is uploaded, so one request says
/// which commits have one. [`find`] asks for each nearby commit in turn, and is used only when
/// the mirror has no list. A cloud landing looks again for every replay it rechecks, because each
/// is a new commit. On 2026-12-23 packs were an hour or more apart, so nearly every one of those
/// 31 requests found nothing, and they delayed the first build of a recheck by about 20 seconds,
/// in which `staging` could move.
pub(super) fn newer(
    url: &str,
    checkout: &Path,
    from: &Commit,
    until: &Commit,
    fetch: &Fetch<'_>,
) -> Result<Option<Found>, String> {
    newer_kind(url, checkout, DEFAULT_KIND, from, until, fetch)
}

fn read_pack(
    url: &str,
    kind: &str,
    commit: Commit,
    behind: usize,
    fetch: &Fetch<'_>,
) -> Result<Option<Found>, String> {
    let name = name_for(kind, &commit);
    let Some(index) = fetch(&format!("{url}/{name}.parts")) else {
        return Ok(None);
    };
    let parts = parse_index(&name, &index)?;
    Ok(Some(Found {
        commit,
        behind,
        parts,
    }))
}

/// The text at `url`, or `None` when `curl` cannot fetch it.
pub fn fetch(url: &str) -> Option<String> {
    let out = Command::new("curl")
        .args(["-fsS", "--retry", "2", url])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The parts that the index of the pack `name` lists, each `<object name> <bytes>`.
fn parse_index(name: &str, index: &str) -> Result<Vec<(String, u64)>, String> {
    let prefix = format!("{name}.part-");
    let parts: Vec<(String, u64)> = index
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (part, bytes) = line
                .trim()
                .split_once(' ')
                .ok_or_else(|| format!("the index of {name} has the line {line:?}"))?;
            let ok = part.strip_prefix(&prefix).is_some_and(|rest| {
                !rest.is_empty() && rest.chars().all(|c| c.is_ascii_alphanumeric())
            });
            if !ok {
                return Err(format!("the index of {name} names the part {part:?}"));
            }
            let bytes = bytes
                .trim()
                .parse()
                .map_err(|_| format!("the index of {name} gives {part} the size {bytes:?}"))?;
            Ok((part.to_owned(), bytes))
        })
        .collect::<Result<_, _>>()?;
    if parts.is_empty() {
        return Err(format!("the index of {name} lists no parts"));
    }
    Ok(parts)
}
