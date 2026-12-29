//! What a cloud session's output says about an unpack of a build pack.

use ignite_core::{ids::TreeId, protocol::hub::PackTaken};

use crate::steps::waited::{observe_pack, observe_startup_pack};
use crate::trees;

pub(crate) fn pack_summary(
    refresh: bool,
    age: Option<u64>,
    products: Option<&[trees::PackProduct]>,
) -> String {
    let when = if refresh {
        "gate refresh"
    } else {
        "lease start"
    };
    let age = age.map_or_else(
        || "unknown".to_owned(),
        |s| format!("{}h {}m {}s", s / 3600, s / 60 % 60, s % 60),
    );
    let contents = match products {
        None => "not recorded".to_owned(),
        Some([]) => "none".to_owned(),
        Some(items) => items
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", "),
    };
    format!("{when}, pack commit age {age}, products: {contents}")
}

/// Says on the session's output what an unpack of a cloud build pack into `tree` did. `took`
/// says what the tree did with a pack it unpacked.
pub(crate) fn report(
    tree: &TreeId,
    result: &std::result::Result<trees::PackOutcome, String>,
    started: std::time::Instant,
    took: &str,
    refresh: bool,
) {
    match result {
        Ok(trees::PackOutcome::Unpacked {
            commit,
            behind,
            bytes,
            products,
            age_seconds,
            dirs,
            touched,
            outside,
            shortfall,
        }) => {
            let pack = PackTaken {
                commit: commit.to_string(),
                behind: u64::try_from(*behind).unwrap_or(u64::MAX),
                age_seconds: *age_seconds,
                bytes: *bytes,
                refresh,
                omitted: shortfall
                    .iter()
                    .flat_map(|short| short.left_out.iter().map(|(dir, _)| dir.clone()))
                    .collect(),
            };
            if refresh {
                observe_pack(pack);
            } else {
                observe_startup_pack(Some(pack));
            }
            if !dirs.is_empty() {
                let summary = pack_summary(refresh, *age_seconds, products.as_deref());
                eprintln!("ignite: {tree} {summary}");
            }
            eprintln!(
                "ignite: {tree} {took} the cloud build pack of {commit} ({behind} commits \
                 behind, {:.0} MB): replaced {}, and {touched} files differ from the pack's, in \
                 {:.1} s",
                *bytes as f64 / 1e6,
                dirs.iter()
                    .cloned()
                    .chain(outside.iter().map(|p| p.display().to_string()))
                    .collect::<Vec<_>>()
                    .join(", "),
                started.elapsed().as_secs_f64(),
            );
            if let Some(shortfall) = shortfall {
                eprintln!(
                    "ignite: pack {}: {shortfall}",
                    commit.as_str().get(..7).unwrap_or(commit.as_str())
                );
            }
        }
        Ok(trees::PackOutcome::Skipped(reason) | trees::PackOutcome::NotUseful(reason)) => {
            eprintln!("ignite: {tree} did not unpack a cloud build pack: {reason}");
        }
        Ok(trees::PackOutcome::NoRoom(short)) => {
            eprintln!("ignite: {tree} did not unpack a cloud build pack: {short}");
        }
        Ok(trees::PackOutcome::InUse(command)) => eprintln!(
            "ignite: {tree} did not unpack a cloud build pack, so it builds from what it holds: \
             {command} is using its build directories"
        ),
        Err(error) => eprintln!(
            "ignite: {tree} did not unpack a cloud build pack, so it builds from what it holds: \
             {error}"
        ),
    }
}
