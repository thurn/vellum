//! Which calibrated families a cloud preflight probes for one ticket.
//!
//! The runtime probe of a calibrated family runs the family's `list` command, which observes the
//! machine's measuring tools and may first install them. On 2026-12-11 a cloud session for a
//! ticket about the client's New Game screen was released within minutes with "counts: runtime
//! probe hung": the `counts` listing installs the pinned Gungraun runner when the container's
//! snapshot lacks it, and that `cargo install`, under the probe's grant of one core, outlasted
//! the probe's 300-second limit. The ticket named no file of the `counts` family.
//!
//! A landing gate does not need such a family's measurement for that change: when a family's
//! listing gives no calibration digest and the change edits none of its `dispatch_paths` (the
//! benchmarks, the limits and the measuring tools), the gate leaves the family to tip
//! verification on a machine that can measure it (`checks::unmeasured`). Preflight follows the
//! same rule before it spends a probe: it skips a family that declares `dispatch_paths` when the
//! ticket names none of those files, its saved branch changes none, and it does not require the
//! family by a `check:` label or a regression. A ticket with no detail, or a family with no
//! `dispatch_paths`, is still probed, because nothing says the gate could leave it.

use std::collections::BTreeSet;

use ignite_core::capacity::BYTES_PER_GB;
use ignite_core::config::CloudPool;
use ignite_core::inputs;
use ignite_core::manifest::{Family, Manifest};
use ignite_core::protocol::tickets::Ticket;
use serde_json::Value;

use crate::trees::CLOUD_HEADROOM_BYTES;

/// Metadata key where a release records the files changed on a ticket's saved branch.
const SAVED_FILES_KEY: &str = "ignite_saved_files";

/// The files and check families a ticket says it touches, as preflight reads them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TicketScope {
    /// Repository files named in the ticket's body or acceptance text.
    pub named: Vec<String>,
    /// Files changed on the ticket's saved branch, from an earlier session's release.
    pub saved: Vec<String>,
    /// Families the ticket requires explicitly (a `check:` label or a regression it fixes).
    pub required: BTreeSet<String>,
}

impl TicketScope {
    /// Reads `ticket`'s named files (only under a top directory in `tracked`, as dispatch
    /// does), its saved branch's files and its explicitly required families.
    pub fn of(ticket: &Ticket, tracked: &[String]) -> Self {
        let named = ignite_hub::routes::dispatch::named_files_in_repository(
            &format!("{}\n{}", ticket.body, ticket.acceptance),
            tracked,
        );
        let saved = ticket
            .metadata
            .get(SAVED_FILES_KEY)
            .and_then(Value::as_array)
            .map_or_default(|items| {
                items
                    .iter()
                    .filter_map(|v| v.as_str().map(str::to_owned))
                    .collect()
            });
        Self {
            named,
            saved,
            required: ignite_hub::routes::dispatch::explicit_check_families(ticket),
        }
    }

    /// Whether the landing gate would leave `family` to tip verification if this container
    /// could not measure it, so that preflight need not probe it.
    pub fn leaves_unprobed(&self, name: &str, family: &Family) -> bool {
        family.dispatch_paths.is_some() && !self.needs(name, family)
    }

    /// Whether the ticket requires `family`, or names or has saved a file of its
    /// `dispatch_paths`.
    fn needs(&self, name: &str, family: &Family) -> bool {
        self.required.contains(name)
            || family.dispatch_paths.as_ref().is_some_and(|own| {
                self.named.iter().chain(&self.saved).any(|path| {
                    own.iter()
                        .any(|pattern| inputs::path_matches(pattern, path))
                })
            })
    }
}

/// The `home` paths of the outside caches (`[pool.cloud] outside_reclaim`) whose family the
/// ticket needs, which an unpack of a build pack keeps where they fit.
pub(crate) fn needed_caches(
    scope: Option<&TicketScope>,
    cloud: Option<&CloudPool>,
    manifest: &Manifest,
) -> Vec<String> {
    let (Some(scope), Some(cloud)) = (scope, cloud) else {
        return Vec::new();
    };
    cloud
        .outside_reclaim
        .values()
        .filter(|cache| {
            manifest
                .families
                .get(&cache.family)
                .is_some_and(|declared| scope.needs(&cache.family, &declared.family))
        })
        .map(|cache| cache.home.clone())
        .collect()
}

/// The workspace order and free bytes to keep for the first build after a claim.
/// Later builds choose their own packs and may use this space.
#[derive(Default)]
pub struct Startup {
    pub paths: Vec<String>,
    pub reserve: u64,
}

impl Startup {
    pub(crate) fn for_ticket(scope: Option<&TicketScope>, cloud: Option<&CloudPool>) -> Self {
        let Some(cloud) = cloud else {
            return Self::default();
        };
        let mut paths = cloud.repack_paths.clone();
        let matched = cloud
            .startup_reserve_gb
            .iter()
            .filter(|(pattern, gb)| {
                **gb > 0
                    && scope.is_some_and(|scope| {
                        scope
                            .named
                            .iter()
                            .chain(&scope.saved)
                            .any(|path| inputs::path_matches(pattern, path))
                    })
            })
            .max_by_key(|(_, gb)| **gb);
        let reserve = matched.map_or(0, |(pattern, gb)| {
            paths.insert(0, pattern.clone());
            u64::from(*gb) * BYTES_PER_GB
        });
        Self { paths, reserve }
    }
}

/// The free bytes with which a container that holds no build outputs can build without a pack:
/// the largest `cold_gb` among the products the gate's families need, and at least the free space
/// below which a build deletes outputs before it starts. Builds after the first reclaim what
/// they do not use, so the sizes are not added up.
pub(crate) fn cold_build_room(manifest: &Manifest, gate_families: &[String]) -> u64 {
    gate_families
        .iter()
        .filter_map(|name| manifest.families.get(name))
        .flat_map(|declared| &declared.family.needs)
        .filter_map(|product| manifest.products.get(product)?.cold_gb)
        .map(|gb| u64::from(gb) * BYTES_PER_GB)
        .fold(CLOUD_HEADROOM_BYTES, u64::max)
}

#[cfg(test)]
#[path = "cloud_preflight_scope_tests.rs"]
mod tests;
