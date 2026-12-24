//! Reviewed check declarations used by the hub's dispatch snapshot.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use ignite_core::config::Os;
use ignite_core::dispatch::{ReadyTicket, RequiredFamily};
use ignite_core::dispatch_pressure::likely_compiles;
use ignite_core::ids::CheckName;
use ignite_core::inputs::path_matches;
use ignite_core::manifest::{AnyPlatform, InputPattern, Kind, Manifest, Platforms, Product, Stage};
use ignite_core::protocol::tickets::{Ticket, TicketType};
use ignite_store::hub::flaky_triage;
use ignite_store::{Result, StoreError};

use crate::upkeep::filing::{CHECKS_KEY, FAULT_KEY};

use super::queue::held;
use routing::Routing;

#[path = "dispatch_routing.rs"]
pub(super) mod routing;

const KEY: &str = "dispatch_check_families";

#[derive(Deserialize, Serialize)]
struct Declaration {
    platforms: Platforms,
    /// Build attribution covers products used for both listing and running.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    products: BTreeSet<String>,
    /// Path patterns for ordinary ticket eligibility.
    paths: BTreeSet<String>,
    /// Present for families that list or run with a product that uses a build slot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    build_paths: Option<BTreeSet<String>>,
}

fn paths<'a>(patterns: impl Iterator<Item = &'a InputPattern>) -> BTreeSet<String> {
    patterns
        .filter_map(|pattern| match pattern {
            InputPattern::Path(path) => Some(path.clone()),
            InputPattern::Crate(_) | InputPattern::CrateLib(_) | InputPattern::CrateClosure => None,
        })
        .collect()
}

fn matches_files(patterns: &BTreeSet<String>, files: &[String]) -> bool {
    files
        .iter()
        .any(|file| patterns.iter().any(|pattern| path_matches(pattern, file)))
}

/// Publishes the path and platform declarations from a reviewed manifest as one snapshot.
/// Every queue reader then sees the same declarations within its database transaction.
pub fn publish(conn: &Connection, manifest: &Manifest) -> Result<()> {
    let declarations: BTreeMap<_, _> = manifest
        .families
        .iter()
        .filter(|(_, declared)| declared.family.kind == Kind::Regression)
        .map(|(name, declared)| {
            let family = &declared.family;
            let inputs = family
                .inputs
                .iter()
                .chain(family.package_inputs.values().flatten())
                .chain(&family.digest_inputs);
            let products = family
                .needs
                .iter()
                .chain(family.list_needs.iter().flatten())
                .filter_map(|name| manifest.products.get(name));
            let build_paths = products.clone().any(Product::uses_build_slot).then(|| {
                paths(
                    inputs
                        .clone()
                        .chain(products.flat_map(|product| &product.inputs)),
                )
            });
            // Seen on 2026-12-06: a family declared `platforms = ["linux"]` and
            // `defer_platforms = ["linux"]`, with inputs covering the engine and the client.
            // Every ticket naming one of those files required it, so dispatch offered nearly
            // every ticket to the one Linux machine while the Macs had no eligible ticket. A
            // family deferred on every platform it lists holds nothing back, and tip
            // verification runs it after the landing, so a worker running it first changes
            // nothing. Such a family is required only through its explicit `dispatch_paths`.
            let fully_deferred =
                !family.platforms.is_any() && family.required_platforms().is_empty();
            // Seen on 2026-12-09: multivac had room for 3 workers and no eligible ticket while
            // 25 were ready, because 89 of 153 open tasks named a file in the `dispatch_paths`
            // of an `after-master` family that multivac does not run. A family with
            // `stage = "after-master"` never runs in a landing gate on a machine that omits it
            // (the gate names it as deferred), and tip verification runs it after `master`
            // moves for every change to its inputs, so requiring the worker's machine to run it
            // first buys little. Its files never make a machine ineligible. A failing regression or a
            // `check:` label still requires it (see `Requirements::for_ticket`).
            let after_master = family.stage == Stage::AfterMaster;
            let paths = match &family.dispatch_paths {
                _ if after_master => BTreeSet::new(),
                Some(patterns) => patterns.iter().cloned().collect(),
                None if fully_deferred => BTreeSet::new(),
                None => paths(inputs),
            };
            (
                name,
                Declaration {
                    platforms: family.platforms.clone(),
                    products: family
                        .needs
                        .iter()
                        .chain(family.list_needs.iter().flatten())
                        .cloned()
                        .collect(),
                    paths,
                    build_paths,
                },
            )
        })
        .collect();
    store(conn, KEY, &declarations)?;
    let routes: BTreeMap<_, _> = manifest
        .families
        .iter()
        .map(|(name, declared)| {
            let family = &declared.family;
            let route = FindingRoute {
                platforms: family.platforms.clone(),
                resources: family.resources.clone(),
            };
            (name, route)
        })
        .collect();
    store(conn, ROUTES_KEY, &routes)
}

fn store(conn: &Connection, key: &str, value: &impl Serialize) -> Result<()> {
    let json =
        serde_json::to_string(value).map_err(|error| StoreError::Invalid(error.to_string()))?;
    conn.execute(
        "INSERT INTO meta (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value WHERE value != excluded.value",
        params![key, json],
    )?;
    Ok(())
}

const ROUTES_KEY: &str = "finding_routes";

/// Where a ticket about one family's checks can run, from the family's declaration: the
/// systems it runs on and the shared resources its checks hold. Published for every family,
/// exploration ones included, which the dispatch snapshot leaves out.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct FindingRoute {
    pub platforms: Platforms,
    #[serde(default)]
    pub resources: Vec<String>,
}

/// The published route of `family`, or none before a manifest is published or for a family it
/// does not declare.
pub fn finding_route(conn: &Connection, family: &str) -> Result<Option<FindingRoute>> {
    Ok(finding_routes(conn)?.remove(family))
}

/// The families whose checks hold a shared resource, which a machine gives one command at a
/// time (`[machine.<name>.resources]`, one when undeclared), so that one session runs their
/// checks one command at a time.
pub fn serial_families(conn: &Connection) -> Result<BTreeSet<String>> {
    Ok(finding_routes(conn)?
        .into_iter()
        .filter(|(_, route)| !route.resources.is_empty())
        .map(|(name, _)| name)
        .collect())
}

/// Load the published routes once for all the checks on a regression ticket.
pub(crate) fn finding_routes(conn: &Connection) -> Result<BTreeMap<String, FindingRoute>> {
    let raw: Option<String> = conn
        .query_row(
            "SELECT value FROM meta WHERE key = ?1",
            [ROUTES_KEY],
            |row| row.get(0),
        )
        .optional()?;
    Ok(raw
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(|error| StoreError::Invalid(error.to_string()))?
        .unwrap_or_default())
}

/// The platforms of each regression family in the published snapshot, by name.
pub(crate) fn platforms(conn: &Connection) -> Result<BTreeMap<String, Platforms>> {
    Ok(declarations(conn)?
        .into_iter()
        .map(|(name, declared)| (name, declared.platforms))
        .collect())
}

/// Empty for an older snapshot or a family that builds no products.
pub fn family_products(conn: &Connection, family: &str) -> Result<Vec<String>> {
    Ok(declarations(conn)?
        .remove(family)
        .map(|d| d.products.into_iter().collect())
        .unwrap_or_default())
}

fn declarations(conn: &Connection) -> Result<BTreeMap<String, Declaration>> {
    let raw: Option<String> = conn
        .query_row("SELECT value FROM meta WHERE key = ?1", [KEY], |row| {
            row.get(0)
        })
        .optional()?;
    Ok(raw
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(|error| StoreError::Invalid(error.to_string()))?
        .unwrap_or_default())
}

/// The check families a ticket needs and whether they come from explicit check-repair data
/// rather than path inference.
pub(super) struct TicketFamilies {
    pub(super) families: Vec<RequiredFamily>,
    pub(super) explicit: bool,
}

/// Fault categories whose `ignite_fault.subject` names the check family (or a qualified check)
/// that the ticket repairs.
const FAMILY_FAULT_CATEGORIES: &[&str] = &[
    "flaky",
    "flaky-always",
    "test-only-regression",
    "incomplete",
    "cannot-run",
    "hung",
    "invalid-entry",
    "not-listed",
    "missed",
];

/// The check families explicitly named by a ticket's structured check-repair data: its
/// `check:<family>` labels, its `ignite_checks` metadata (excluding cross-family `flaky-triage`
/// batches), and its `ignite_fault` metadata for check-repair categories.
pub fn explicit_check_families(ticket: &Ticket) -> BTreeSet<String> {
    let mut families = BTreeSet::new();
    let fault = ticket.metadata.get(FAULT_KEY);
    let category = fault
        .and_then(|value| value.get("category"))
        .and_then(serde_json::Value::as_str);
    let subject = fault
        .and_then(|value| value.get("subject"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();

    for label in &ticket.labels {
        if let Some(family) = label.strip_prefix("check:")
            && !family.is_empty()
        {
            families.insert(family.to_owned());
        }
    }

    if category != Some(flaky_triage::CATEGORY)
        && let Some(checks) = ticket
            .metadata
            .get(CHECKS_KEY)
            .and_then(serde_json::Value::as_array)
    {
        for check in checks.iter().filter_map(serde_json::Value::as_str) {
            if let Ok(parsed) = check.parse::<CheckName>() {
                families.insert(parsed.family().to_owned());
            }
        }
    }

    if let Some(category) = category
        && !subject.is_empty()
    {
        if category == "audit" {
            if let Ok(parsed) = subject.parse::<CheckName>() {
                families.insert(parsed.family().to_owned());
            }
        } else if FAMILY_FAULT_CATEGORIES.contains(&category) {
            let family = subject
                .split_once(':')
                .map_or(subject, |(family, _)| family);
            if !family.is_empty() {
                families.insert(family.to_owned());
            }
        }
    }

    families
}

pub(super) struct Requirements {
    declarations: BTreeMap<String, Declaration>,
    regressions: HashMap<String, Vec<CheckName>>,
    /// What each machine offers and what a ticket's labels and files make it need.
    pub(super) routing: Routing,
}

impl Requirements {
    pub(super) fn load(conn: &Connection) -> Result<Self> {
        let declarations = declarations(conn)?;
        let mut statement =
            conn.prepare("SELECT ticket, check_name FROM regressions WHERE state IN (?1, ?2)")?;
        let rows = statement.query_map(held::FAILING, |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut regressions: HashMap<String, Vec<CheckName>> = HashMap::new();
        for row in rows {
            let (ticket, check) = row?;
            let checks = regressions.entry(ticket).or_default();
            // Old records may predate qualified check names. They still mark a regression.
            checks.extend(check.parse::<CheckName>().ok());
        }
        Ok(Self {
            declarations,
            regressions,
            routing: Routing::load(conn)?,
        })
    }

    /// The checks the ticket repairs, by name: those of its failing regressions, its
    /// `ignite_checks` metadata, and an `ignite_fault` subject that is a qualified check name.
    pub(super) fn checks(&self, ticket: &Ticket) -> Vec<CheckName> {
        let mut checks: Vec<CheckName> = self
            .regressions
            .get(ticket.id.as_str())
            .cloned()
            .unwrap_or_default();
        let listed = ticket
            .metadata
            .get(CHECKS_KEY)
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_str);
        let subject = ticket
            .metadata
            .get(FAULT_KEY)
            .and_then(|fault| fault.get("subject"))
            .and_then(serde_json::Value::as_str);
        for check in listed.chain(subject) {
            if let Ok(parsed) = check.parse::<CheckName>()
                && !checks.contains(&parsed)
            {
                checks.push(parsed);
            }
        }
        checks
    }

    pub(super) fn is_regression(&self, ticket: &str) -> bool {
        self.regressions.contains_key(ticket)
    }

    /// Estimate from the reviewed landing checks before the ticket has a tree or a build record.
    /// Use declared path patterns because per-check inputs are known only after listing checks.
    ///
    /// A bug always counts as build work. Which files its fix touches is unknown until someone
    /// reproduces it, so the files its text names are what to read (a report, a guide), not
    /// what it will change. Judged by those files, a burst of thirteen bug reports passed as
    /// light work and started on one machine within 80 seconds, past the build-ticket limit
    /// and the pacing between build handoffs.
    pub(super) fn needs_build_slot(
        &self,
        ticket: &Ticket,
        os: Option<Os>,
        cores: f64,
        files: &[String],
    ) -> bool {
        let explicit_builds = |name: &str| {
            self.declarations
                .get(name)
                .is_some_and(|family| family.build_paths.is_some())
        };
        ticket.ticket_type == TicketType::Bug
            || likely_compiles(cores, files)
            || self
                .regressions
                .get(ticket.id.as_str())
                .is_some_and(|checks| checks.iter().any(|check| explicit_builds(check.family())))
            || explicit_check_families(ticket)
                .iter()
                .any(|family| explicit_builds(family))
            || self.declarations.values().any(|family| {
                os.is_none_or(|os| family.platforms.supports(os))
                    && family
                        .build_paths
                        .as_ref()
                        .is_some_and(|paths| matches_files(paths, files))
            })
    }

    /// The capabilities the ticket `id` needs from its labels, its ancestors' labels and the
    /// files it names (resolved to repository paths), and a hub command its text names, each
    /// with its source.
    pub(super) fn needs(
        &self,
        conn: &Connection,
        id: &ignite_core::ids::TicketId,
        files: &[String],
        text: &str,
    ) -> Result<Vec<ignite_core::needs::Need>> {
        self.routing.needs(conn, id, files, text)
    }

    fn required_family(&self, name: &str) -> RequiredFamily {
        RequiredFamily {
            name: name.to_owned(),
            platforms: self
                .declarations
                .get(name)
                .map_or(Platforms::Any(AnyPlatform::Any), |declared| {
                    declared.platforms.clone()
                }),
        }
    }

    /// What brought `family` into the ticket's requirements, for a reason the placement test
    /// gives ([`ignite_core::placeable`]): a failing regression, a `check:` label, other
    /// check-repair data, or the first of `files` that matches the family's dispatch paths.
    pub(super) fn family_source(&self, ticket: &Ticket, family: &str, files: &[String]) -> String {
        if let Some(check) = self
            .regressions
            .get(ticket.id.as_str())
            .and_then(|checks| checks.iter().find(|check| check.family() == family))
        {
            return format!("its failing regression `{}`", check.as_str());
        }
        let label = format!("check:{family}");
        if ticket.labels.contains(&label) {
            return format!("label `{label}`");
        }
        if explicit_check_families(ticket).contains(family) {
            return "its check-repair metadata".to_owned();
        }
        self.declarations
            .get(family)
            .and_then(|declared| {
                files
                    .iter()
                    .find(|file| declared.paths.iter().any(|p| path_matches(p, file)))
            })
            .map_or_else(|| "its named files".to_owned(), |file| format!("`{file}`"))
    }

    pub(super) fn for_ticket(
        &self,
        ticket: &Ticket,
        os: Option<Os>,
        files: &[String],
    ) -> TicketFamilies {
        if let Some(checks) = self.regressions.get(ticket.id.as_str()) {
            let families = checks
                .iter()
                .map(CheckName::family)
                .collect::<BTreeSet<_>>()
                .into_iter()
                .map(|name| self.required_family(name))
                .collect();
            return TicketFamilies {
                families,
                explicit: true,
            };
        }
        let explicit = explicit_check_families(ticket);
        if !explicit.is_empty() {
            let families = explicit
                .iter()
                .map(|name| self.required_family(name))
                .collect();
            return TicketFamilies {
                families,
                explicit: true,
            };
        }
        let families = self
            .declarations
            .iter()
            .filter(|(_, declared)| {
                os.is_none_or(|os| declared.platforms.supports(os))
                    && matches_files(&declared.paths, files)
            })
            .map(|(name, declared)| RequiredFamily {
                name: name.clone(),
                platforms: declared.platforms.clone(),
            })
            .collect();
        TicketFamilies {
            families,
            explicit: false,
        }
    }
}

#[cfg(test)]
#[path = "dispatch_families_tests.rs"]
mod tests;

// A worker can use an existing build only on the machine that actually
// reserved the task. An old capacity sample leaves the ordinary order alone.
pub(crate) fn warm_products(
    conn: &Connection,
    ticket: &Ticket,
    now: ignite_core::time::Timestamp,
) -> Result<Vec<String>> {
    use ignite_core::{machine_speed::Speed, placement};
    use ignite_store::hub::{capacity, fleet};
    if ticket.assignee.is_some() || !super::adaptive::enabled(conn)? {
        return Ok(Vec::new());
    }
    let Some((machine, _, _)) = fleet::reservation_of(conn, ticket.id.as_str())? else {
        return Ok(Vec::new());
    };
    let Some((at, report)) = capacity::for_machine(conn, &machine, now)? else {
        return Ok(Vec::new());
    };
    if at < now.plus_seconds(-placement::REPORT_MAX_AGE_S)
        || !(report.queue_seconds.is_finite()
            && report.queue_seconds >= 0.
            && report.queue_seconds < placement::cold_seconds(&report, Speed::ONE, 1))
    {
        return Ok(Vec::new());
    }
    let paths = super::named_files(&format!("{}\n{}", ticket.body, ticket.acceptance));
    let mut products = BTreeSet::new();
    let verified = verified_families(ticket);
    for (name, family) in declarations(conn)? {
        if verified.contains(&name) || matches_files(&family.paths, &paths) {
            products.extend(family.products);
        }
    }
    Ok(products.into_iter().collect())
}

/// The families of the checks that `ticket` asks the fleet to run on `staging`, if it is such a
/// request.
fn verified_families(ticket: &Ticket) -> BTreeSet<String> {
    crate::routes::checks::baseline::Request::of(ticket).map_or_else(BTreeSet::new, |request| {
        let checks = request.checks.iter();
        checks.map(|c| c.key.check.family().to_owned()).collect()
    })
}

/// The paths that the checks of the request `ready` to verify a staging failure read, by which
/// placement finds the build outputs its run needs. Such a request names no files.
pub(super) fn verified_paths(conn: &Connection, ready: &ReadyTicket) -> Result<Vec<String>> {
    let Some(ticket) = ignite_store::hub::tickets::load(conn, ready.id.as_str())? else {
        return Ok(Vec::new());
    };
    let mut declared = declarations(conn)?;
    let paths: BTreeSet<String> = verified_families(&ticket)
        .iter()
        .filter_map(|family| declared.remove(family))
        .flat_map(|family| family.paths)
        .collect();
    Ok(paths.into_iter().collect())
}
