//! Choosing which of a build pack's folders to unpack when the disk cannot hold them all.
//!
//! A pack holds every Cargo target directory a cloud worker might use, over 30 GB unpacked, and
//! a Codex Cloud container's disk is 32 GiB. The manifest gives each folder's unpacked size
//! (`sizes`), so before extracting, the unpack compares their total, plus room for
//! the download or Cargo's own writes, with the free space on the staging volume. If the pack
//! does not fit, target directories are left out, largest first, until it does. A target directory
//! left out stays as the checkout had it, and Cargo builds into it on demand.
//!
//! A target directory whose workspace the configured paths name is left out only after every
//! other folder: those are `[pool.cloud] repack_paths`, the paths whose change makes a cloud
//! build slow, so their workspace's build is the one the pack exists for. When even those do not
//! fit, the workspace of the last pattern listed may be left out too, then the one before it, so
//! a small disk still takes the first-listed workspace's build ([`fit_required`]). When not even
//! the first-listed workspace's build fits, nothing is unpacked.
//!
//! The manifest may also size folders inside a target directory (`parts`), such as the build
//! directory of a profile that few checks use. [`split`] lists each of them beside what is left
//! of its target directory, and each may be left out while the rest is unpacked. On
//! December 27, 2026 the shared build directory held 30 GB, no container with 14 to 19 GB free
//! could take it whole, and 8.8 GB of it was a profile that only nightly checks build.

use std::fmt;
use std::path::Path;

/// Free space kept beyond the unpacked folders, for what Cargo writes while it builds.
pub(super) const MARGIN: u64 = 4_000_000_000;

/// What did not fit, as an unpack reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortfall {
    /// The folders left out, relative to the pack's root, with their unpacked bytes.
    pub left_out: Vec<(String, u64)>,
    /// Free bytes on the staging volume before the download.
    pub free: u64,
    /// Bytes the whole pack needed: every folder's unpacked size plus the reserved space.
    pub needed: u64,
    /// Folders of `left_out` that the ticket's checks use, so this container builds them from
    /// nothing or does without them.
    pub unkept: Vec<String>,
}

impl fmt::Display for Shortfall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let left_out: Vec<String> = self
            .left_out
            .iter()
            .map(|(dir, bytes)| format!("{dir} ({})", gb(*bytes)))
            .collect();
        write!(
            f,
            "left out {} for lack of space: {} free, {} needed",
            left_out.join(", "),
            gb(self.free),
            gb(self.needed)
        )?;
        if !self.unkept.is_empty() {
            write!(
                f,
                "; the ticket's checks use {}, which did not fit",
                self.unkept.join(", ")
            )?;
        }
        Ok(())
    }
}

/// `bytes` in gigabytes, to one decimal.
pub(super) fn gb(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / 1e9)
}

/// Why a pack was not taken for lack of disk space.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoRoom {
    /// The sizes compared, for the command's output.
    pub reason: String,
    /// How many more bytes must be free before the pack can be tried again.
    pub missing: u64,
    /// Free bytes on the staging volume when the sizes were compared.
    pub free: u64,
}

impl fmt::Display for NoRoom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.reason)
    }
}

/// Disk space for one attempt. Measure before starting any downloads. By the time the
/// manifest arrives, an unpredictable number of compressed parts may already be on disk.
/// Counting those files against the space for Cargo made identical checkouts omit different
/// folders, including the Clippy cache.
#[derive(Clone, Copy, Debug)]
pub(super) struct Space {
    free: Option<u64>,
    reserve: u64,
    full_download: u64,
}

/// The disk must hold a window of compressed parts alongside the extracted files. The feeder
/// deletes the parts as it reads them, so Cargo can use that same space after extraction.
pub(super) fn download_space(
    parts: &[(String, u64)],
    free: Option<u64>,
    reserve: u64,
) -> Result<Space, NoRoom> {
    let bytes = super::stream::download_bytes(parts);
    match free {
        Some(free) if free < reserve => Err(NoRoom {
            reason: format!(
                "the first build needs {} free before restoring any outputs, and the disk has {} free",
                gb(reserve),
                gb(free)
            ),
            missing: reserve - free,
            free,
        }),
        Some(free) if free < bytes => Err(NoRoom {
            reason: format!(
                "downloading the pack needs {}, and the disk has {} free",
                gb(bytes),
                gb(free)
            ),
            missing: bytes - free,
            free,
        }),
        _ => Ok(Space {
            free,
            reserve: bytes.max(MARGIN).max(reserve),
            full_download: parts.iter().map(|(_, bytes)| *bytes).sum(),
        }),
    }
}

/// What fits.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Fit {
    /// Everything fits, or the free space or the sizes are unknown.
    All,
    /// Everything fits once these folders are left out.
    Without(Shortfall),
    /// Not even the folders that are never left out fit, for the reason given.
    Nothing(NoRoom),
}

/// `sizes` with each folder of `parts` listed on its own and taken off the folder that holds it.
/// A part that no folder of `sizes` holds is ignored.
pub(super) fn split(sizes: &[(String, u64)], parts: &[(String, u64)]) -> Vec<(String, u64)> {
    let mut folders = sizes.to_vec();
    for (part, bytes) in parts {
        let holder = folders
            .iter_mut()
            .find(|(dir, _)| part != dir && Path::new(part).starts_with(dir));
        if let Some((_, whole)) = holder {
            *whole = whole.saturating_sub(*bytes);
            folders.push((part.clone(), *bytes));
        }
    }
    folders
}

/// Whether leaving out `dir` leaves out `other` too: it is the same folder, or its path ends in
/// `dir`. Cargo hard-links a workspace's binaries (`app/target/release`) to the units in a shared
/// build directory (`target/release`), so the archive stores one of the two as a link to the
/// other, and `tar` fails on a link whose file it was told to leave out. Its `--exclude` matches
/// in the same way.
fn goes_with(dir: &str, other: &str) -> bool {
    other
        .strip_suffix(dir)
        .is_some_and(|rest| rest.is_empty() || rest.ends_with('/'))
}

/// Which of the pack's folders to leave out. `sizes` are the manifest's (folder and unpacked
/// bytes), `droppable` the folders that may be left out when the disk is short, and `space` the
/// room available before downloading the pack.
pub(super) fn fit(sizes: &[(String, u64)], droppable: &[String], space: Space) -> Fit {
    let Some(free) = space.free else {
        return Fit::All;
    };
    if sizes.is_empty() {
        return Fit::All;
    }
    let needed = sizes
        .iter()
        .map(|(_, bytes)| *bytes)
        .sum::<u64>()
        .saturating_add(space.reserve);
    if needed <= free {
        return Fit::All;
    }
    let mut candidates: Vec<&(String, u64)> = sizes
        .iter()
        .filter(|(dir, _)| droppable.contains(dir))
        .collect();
    candidates.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let mut left = needed;
    let mut left_out = Vec::new();
    for (dir, _) in &candidates {
        if left <= free {
            break;
        }
        for (other, bytes) in &candidates {
            if goes_with(dir, other) && !left_out.iter().any(|(out, _)| out == other) {
                left -= bytes;
                left_out.push((other.clone(), *bytes));
            }
        }
    }
    if left > free {
        let reason = format!(
            "even without {}, the pack needs {}, and the disk has {} free ({} for the whole \
             pack, with a margin of {})",
            if left_out.is_empty() {
                "any folder".to_owned()
            } else {
                left_out
                    .iter()
                    .map(|(dir, _)| dir.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            },
            gb(left),
            gb(free),
            gb(needed),
            gb(space.reserve)
        );
        return Fit::Nothing(NoRoom {
            reason,
            missing: left - free,
            free,
        });
    }
    Fit::Without(Shortfall {
        left_out,
        free,
        needed,
        unkept: Vec::new(),
    })
}

/// [`fit_required`], keeping the folders of `wanted`, which the ticket's checks use, where
/// they fit. A wanted folder ranks just below the first-listed workspace of `required`: every
/// other droppable folder is left out before it, and so are the later workspaces. When it does
/// not fit even then, the choice is the one `fit_required` makes without it, and the result
/// names it in [`Shortfall::unkept`].
///
/// A count ticket's container otherwise dropped the count gate's 2.5 GB build to keep a client
/// build it had no use for, and then spent over an hour building the gate from nothing.
pub(super) fn fit_wanted(
    sizes: &[(String, u64)],
    targets: &[String],
    required: &[String],
    wanted: &[String],
    space: Space,
) -> Fit {
    if !wanted.is_empty() {
        let kept = fit_required(sizes, targets, required, wanted, space);
        if !matches!(kept, Fit::Nothing(_)) {
            return kept;
        }
    }
    let mut result = fit_required(sizes, targets, required, &[], space);
    if let Fit::Without(shortfall) = &mut result {
        shortfall.unkept = shortfall
            .left_out
            .iter()
            .map(|(dir, _)| dir.clone())
            .filter(|dir| wanted.contains(dir))
            .collect();
    }
    result
}

/// [`fit`] where `droppable` is every folder of `sizes` except the target directories in
/// `targets` whose workspace `required` names ([`is_required`]). When those do not fit, the
/// patterns at the end of `required` are given up one at a time, so their workspaces' target
/// directories may be left out too, and the first pattern's workspace is the last one kept.
/// The folders of `wanted` are never left out.
fn fit_required(
    sizes: &[(String, u64)],
    targets: &[String],
    required: &[String],
    wanted: &[String],
    space: Space,
) -> Fit {
    let full_reserve = space.full_download.max(space.reserve);
    if full_reserve == space.reserve {
        return fit_workspaces(sizes, targets, required, wanted, space).1;
    }
    // Use the space saved by streaming to keep more of the selected workspaces. Requiring
    // an additional workspace just because the download is smaller can cost the first
    // workspace a profile it could otherwise keep.
    let full = Space {
        reserve: full_reserve,
        ..space
    };
    let (kept, baseline) = fit_workspaces(sizes, targets, required, wanted, full);
    let required = match baseline {
        Fit::Nothing(_) => required,
        _ => &required[..kept],
    };
    fit_workspaces(sizes, targets, required, wanted, space).1
}

fn fit_workspaces(
    sizes: &[(String, u64)],
    targets: &[String],
    required: &[String],
    wanted: &[String],
    space: Space,
) -> (usize, Fit) {
    let mut kept = required.len();
    loop {
        let droppable: Vec<String> = sizes
            .iter()
            .filter(|(dir, _)| {
                // A pack can hold a whole Cargo target while products name its profiles.
                let used = targets
                    .iter()
                    .any(|target| Path::new(target).starts_with(dir));
                !(used && is_required(dir, &required[..kept]) || wanted.contains(dir))
            })
            .map(|(dir, _)| dir.clone())
            .collect();
        match fit(sizes, &droppable, space) {
            Fit::Nothing(_) if kept > 1 => kept -= 1,
            result => return (kept, result),
        }
    }
}

/// Whether a pattern of `required` lies in the workspace of the target directory `dir`, which
/// is the directory holding it.
pub(super) fn is_required(dir: &str, required: &[String]) -> bool {
    let workspace = dir.rsplit_once('/').map_or("", |(parent, _)| parent);
    required
        .iter()
        .any(|pattern| workspace.is_empty() || pattern.starts_with(&format!("{workspace}/")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_target_is_required_when_a_pattern_lies_in_its_workspace() {
        let required = ["engine/crates/**".to_owned()];
        assert!(is_required("engine/target", &required));
        assert!(!is_required("client/target", &required));
        assert!(!is_required("engine/target", &[]));
    }

    fn sizes(gb: &[(&str, u64)]) -> Vec<(String, u64)> {
        gb.iter()
            .map(|(dir, n)| ((*dir).to_owned(), n * 1_000_000_000))
            .collect()
    }

    fn space(gb: u64) -> Space {
        download_space(&[], Some(gb * 1_000_000_000), 0).unwrap()
    }

    #[test]
    fn the_download_and_cargo_share_the_larger_reservation() {
        let files = sizes(&[("target", 18)]);
        let parts = sizes(&[("part-00", 3), ("part-01", 3)]);
        let available = |gb: u64| download_space(&parts, Some(gb * 1_000_000_000), 0).unwrap();
        assert_eq!(fit(&files, &[], available(24)), Fit::All);
        let Fit::Nothing(short) = fit(&files, &[], available(23)) else {
            panic!("the files and the download need 24 GB");
        };
        assert_eq!(short.missing, 1_000_000_000);
    }

    #[test]
    fn a_disk_short_for_every_required_target_keeps_the_first_listed_workspace() {
        let sizes = sizes(&[("engine/target", 10), ("client/target", 10), ("gate", 2)]);
        let targets = ["engine/target/debug".to_owned(), "client/target".to_owned()];
        let required = ["engine/crates/**".to_owned(), "client/crates/**".to_owned()];
        // Both targets need 24 GB with the margin; the engine's alone, 14 GB.
        let Fit::Without(shortfall) = fit_required(&sizes, &targets, &required, &[], space(15))
        else {
            panic!("expected the engine's target to fit");
        };
        let left: Vec<&str> = shortfall.left_out.iter().map(|(d, _)| d.as_str()).collect();
        assert_eq!(left, ["client/target", "gate"]);
        // With room for both, the client's target is not given up for the gate.
        let Fit::Without(shortfall) = fit_required(&sizes, &targets, &required, &[], space(24))
        else {
            panic!("expected both targets to fit");
        };
        assert_eq!(shortfall.left_out, [("gate".to_owned(), 2_000_000_000)]);
        assert!(matches!(
            fit_required(&sizes, &targets, &required, &[], space(13)),
            Fit::Nothing(_)
        ));
    }

    #[test]
    fn a_part_is_left_out_with_the_binaries_linked_to_it_and_the_rest_is_kept() {
        let whole = sizes(&[("target", 15), ("engine/target", 4), ("gate", 4)]);
        let parts = sizes(&[
            ("target/release", 5),
            ("engine/target/release", 1),
            ("engine/target/clippy", 2),
            ("elsewhere/release", 9),
        ]);
        let folders = split(&whole, &parts);
        assert_eq!(
            folders,
            sizes(&[
                ("target", 10),
                ("engine/target", 1),
                ("gate", 4),
                ("target/release", 5),
                ("engine/target/release", 1),
                ("engine/target/clippy", 2),
            ])
        );
        let targets = ["target".to_owned(), "engine/target".to_owned()];
        let required = ["engine/crates/**".to_owned()];
        // 27 GB with the margin; the units and their binaries go together, and are enough.
        let Fit::Without(shortfall) = fit_required(&folders, &targets, &required, &[], space(21))
        else {
            panic!("expected the rest to fit");
        };
        assert_eq!(
            shortfall.left_out,
            sizes(&[("target/release", 5), ("engine/target/release", 1)])
        );
        // The debug units and binaries, 11 GB, fit a container with 15 GB free.
        assert!(matches!(
            fit_required(&folders, &targets, &required, &[], space(15)),
            Fit::Without(_)
        ));
        assert!(matches!(
            fit_required(&folders, &targets, &required, &[], space(14)),
            Fit::Nothing(_)
        ));
    }
}
