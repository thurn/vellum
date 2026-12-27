//! `ignite plan check <epic>`: the shape of an epic's ticket graph. It reports the ticket count
//! and how many are ready at the start, the longest chain, the estimated effort remaining,
//! dependencies between tickets that name no file in common, tickets that name no files,
//! paths that the repository does not hold, `lane:` groups that are not chains, new names that
//! another epic's design also claims, and problems that stall a run. It fails when a blocking dependency leaves the outermost epic.

use std::collections::{BTreeMap, HashMap, HashSet};

use ignite_core::design::{Overlap, design_parents, overlaps};
use ignite_core::fleet::FleetView;
use ignite_core::plan::Plan;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::tickets::{Graph, Ticket};
use ignite_core::work_estimate::needs_estimate;
use serde_json::{Value, json};

use ignite_hub::routes::dispatch::{
    CLOUD_MACHINE, crate_directories, edit_crates, named_files, named_files_in_repository,
    resolve_named_file,
};

use crate::args::PlanCommand;
use crate::ticket::ids::spelled;
use crate::ticket::{Failure, Hub};

/// The width of the label column.
const LABEL_WIDTH: usize = 15;

pub fn run(command: &PlanCommand) -> Reply {
    let PlanCommand::Check { epic } = command;
    load(epic).unwrap_or_else(Failure::into_reply)
}

fn load(epic: &str) -> Result<Reply, Failure> {
    let cwd = std::env::current_dir().unwrap_or_default();
    let hub = Hub::load(&cwd, "ignite".to_owned(), |name| std::env::var(name).ok())?;
    check(&hub, epic, &cwd)
}

fn fleet_plan(hub: &Hub, epic: &str) -> Result<Plan, Failure> {
    let epic: Ticket = decode(hub.get(&["tickets", epic], &[])?.json()?)?;
    let query = [("ancestor", epic.id.to_string()), ("all", "1".to_owned())];
    let tickets = decode(hub.get(&["tickets"], &query)?.json()?)?;
    // A closed ticket blocks nothing. Asking for the whole history can time out.
    let graph: Graph = decode(hub.get(&["graph"], &[])?.json()?)?;
    let fleet: FleetView = decode(hub.get(&["fleet"], &[])?.json()?)?;
    // The graph leaves out long text, so read the designs that tickets name sections of.
    let mut designs = BTreeMap::new();
    for parent in design_parents(&graph) {
        let ticket: Ticket = decode(hub.get(&["tickets", parent.as_str()], &[])?.json()?)?;
        designs.insert(parent, ticket.design);
    }
    let overlaps = overlaps(&epic, &graph, &designs);
    // Dispatch accepts a pin to the configured cloud pool even when it has no sessions.
    let cloud = fleet.cloud.map(|_| CLOUD_MACHINE.to_owned());
    let mut plan = Plan::new(
        epic,
        tickets,
        graph,
        fleet
            .machines
            .into_iter()
            .map(|machine| machine.name)
            .chain(cloud),
        fleet.settings.providers.into_keys(),
    );
    plan.overlaps = overlaps;
    Ok(plan)
}

pub(crate) fn check(hub: &Hub, epic: &str, cwd: &std::path::Path) -> Result<Reply, Failure> {
    let mut plan: Plan = if hub.cloud {
        decode(hub.get(&["plan"], &[("epic", epic.to_owned())])?.json()?)?
    } else {
        fleet_plan(hub, epic)?
    };
    // The repository's files, which short paths are resolved against. Without them every named
    // path is taken as it is written.
    let repository = ignite_git::tracked::toplevel(cwd)
        .and_then(|root| {
            let tracked = ignite_git::tracked::files(&root)?;
            Ok(Repository { root, tracked })
        })
        .ok();
    keep_new(&mut plan.overlaps, |name| {
        // Without a checkout nothing says whether a name is new, so none is reported.
        repository
            .as_ref()
            .is_none_or(|repository| declared_or_used(&repository.root, name))
    });
    Ok(Graphs {
        plan: &plan,
        repository: repository.as_ref(),
    }
    .reply())
}

/// Drops the names that the code already has: two plans may both use an existing entry.
fn keep_new(overlaps: &mut Vec<Overlap>, exists: impl Fn(&str) -> bool) {
    overlaps.retain(|overlap| !exists(&overlap.name));
}

/// Whether the checkout's Rust files write `name` as a whole word. Also true when git cannot
/// answer, since the warning is only advice.
fn declared_or_used(root: &std::path::Path, name: &str) -> bool {
    let pattern = format!("(^|[^A-Za-z0-9_]){name}([^A-Za-z0-9_]|$)");
    ignite_git::tracked::matching_lines(root, &pattern).map_or(true, |files| {
        files.iter().any(|file| {
            std::path::Path::new(file)
                .extension()
                .is_some_and(|extension| extension == "rs")
        })
    })
}

fn decode<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, Failure> {
    serde_json::from_value(value).map_err(|error| Failure::new(Exit::Usage, error))
}

/// An epic's tickets and the graph around them, ready to be reported on.
struct Graphs<'a> {
    plan: &'a Plan,
    /// The repository the named paths are in; `None` when unknown.
    repository: Option<&'a Repository>,
}

/// The checkout `plan check` runs in.
struct Repository {
    root: std::path::PathBuf,
    /// Every file git tracks, relative to the root.
    tracked: Vec<String>,
}

impl Graphs<'_> {
    fn reply(&self) -> Reply {
        let live: Vec<&Ticket> = self.plan.tickets.iter().collect();
        let deps = self.dependencies();
        let external = self.external_edges();
        let exit = if external.is_empty() {
            Exit::Success
        } else {
            Exit::CheckFailed
        };
        let mut missing: Vec<(&str, Vec<String>)> = Vec::new();
        let files: HashMap<&str, Vec<String>> = live
            .iter()
            .map(|ticket| {
                let (found, absent) = resolve(&paths(ticket), self.repository);
                if !absent.is_empty() {
                    missing.push((ticket.id.as_str(), absent));
                }
                (ticket.id.as_str(), found)
            })
            .collect();

        let mut lines = Vec::new();
        let ready = self.plan.ready;
        lines.push(row(
            "tickets",
            &format!("{}, ready at the start {ready}", live.len()),
        ));
        lines.push(row("longest chain", &self.chain(&live, &deps)));
        lines.extend(self.forecast(&live));
        lines.extend(external);
        lines.extend(self.suspect_edges(&deps, &files));
        lines.extend(self.nameless(&live, &files));
        lines.extend(missing.iter().map(|(id, absent)| {
            let verb = if absent.len() == 1 { "does" } else { "do" };
            row(
                "missing file",
                &format!(
                    "{} names {}, which {verb} not exist",
                    self.short(id),
                    absent.join(", ")
                ),
            )
        }));
        lines.extend(self.missing_crate_edit_paths(&live));
        lines.extend(self.lanes(&live, &deps));
        lines.extend(self.claimed_twice());
        lines.extend(self.unplaceable());
        lines.extend(self.epic_edges());
        lines.extend(self.reports(&live));
        lines.extend(self.moved_in(&live));
        Reply {
            exit,
            text: lines.join("\n"),
            json: Some(json!({"epic": spelled(self.plan.epic.as_str()), "lines": lines})),
            handle: None,
        }
    }

    fn missing_crate_edit_paths(&self, live: &[&Ticket]) -> Vec<String> {
        let Some(Repository { tracked, .. }) = self.repository else {
            return Vec::new();
        };
        let mut lines = Vec::new();
        for ticket in live {
            let text = format!("{}\n{}", ticket.body, ticket.acceptance);
            let crates = edit_crates(&text);
            if crates.is_empty() {
                continue;
            }
            let files = named_files_in_repository(&text, tracked);
            let (files, _) = resolve(&files, self.repository);
            for name in crates {
                let mut dirs = crate_directories(name, tracked);
                if dirs.is_empty() {
                    dirs = crate_directories(name, &files);
                }
                let dirs: Vec<String> = dirs.into_iter().map(|dir| format!("{dir}/")).collect();
                if files
                    .iter()
                    .any(|file| dirs.iter().any(|dir| file.starts_with(dir)))
                {
                    continue;
                }
                let location = if dirs.is_empty() {
                    "with a repository-relative path in that crate".to_owned()
                } else {
                    format!("under {}", dirs.join(" or "))
                };
                lines.push(row(
                    "crate path",
                    &format!(
                        "{} declares {name}. Name a file to edit {location}.",
                        self.short(ticket.id.as_str())
                    ),
                ));
            }
        }
        lines
    }

    fn forecast(&self, live: &[&Ticket]) -> Vec<String> {
        let mut lines = vec![row("agent effort", &self.plan.forecast)];
        let missing: Vec<&str> = live
            .iter()
            .filter(|ticket| needs_estimate(ticket))
            .map(|ticket| ticket.id.as_str())
            .collect();
        if !missing.is_empty() {
            lines.push(row("needs estimate", &self.list(&missing, "and")));
        }
        lines
    }

    /// Each live ticket's blocking dependencies on other live tickets of the epic, in order.
    fn dependencies(&self) -> BTreeMap<&str, Vec<&str>> {
        let mut deps: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for edge in &self.plan.edges {
            deps.entry(edge.src.as_str())
                .or_default()
                .push(edge.dst.as_str());
        }
        deps
    }

    /// A prerequisite outside the outermost epic cannot share its worker allocation. An edge the
    /// user approved as external (`ticket dep add --external`) is left out.
    fn external_edges(&self) -> Vec<String> {
        self.plan
            .external
            .iter()
            .map(|edge| {
                row(
                    "external edge",
                    &format!(
                        "{} depends on {} outside epic {}",
                        spelled(edge.src.as_str()),
                        spelled(edge.dst.as_str()),
                        spelled(edge.epic.as_str())
                    ),
                )
            })
            .collect()
    }

    /// The ticket as printed: its ID after the epic's, such as `.12`, or in full with a `T`.
    fn short(&self, id: &str) -> String {
        match id.strip_prefix(self.plan.epic.as_str()) {
            Some(rest) if rest.starts_with('.') => rest.to_owned(),
            _ => spelled(id),
        }
    }

    fn list(&self, ids: &[&str], last: &str) -> String {
        let names: Vec<String> = ids.iter().map(|id| self.short(id)).collect();
        match names.split_last() {
            Some((tail, head)) if !head.is_empty() => {
                format!("{} {last} {tail}", head.join(", "))
            }
            _ => names.join(""),
        }
    }

    /// The longest run of tickets that each depend on the one before, from the one that needs
    /// nothing to the one at the end.
    fn chain(&self, live: &[&Ticket], deps: &BTreeMap<&str, Vec<&str>>) -> String {
        let mut best: HashMap<&str, Vec<&str>> = HashMap::new();
        for ticket in live {
            longest(ticket.id.as_str(), deps, &mut best, &mut HashSet::new());
        }
        let mut chains: Vec<&Vec<&str>> = best.values().collect();
        chains.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
        let Some(chain) = chains.first() else {
            return "0".to_owned();
        };
        let mut path = chain.iter().rev();
        let first = path.next().map_or_default(|id| spelled(id));
        let rest: Vec<String> = path.map(|id| self.short(id)).collect();
        let tail = rest.iter().fold(String::new(), |mut tail, id| {
            tail.push_str(" > ");
            tail.push_str(id);
            tail
        });
        format!("{}: {first}{tail}", chain.len())
    }

    /// A dependency between two tickets that both name files and share none.
    fn suspect_edges(
        &self,
        deps: &BTreeMap<&str, Vec<&str>>,
        files: &HashMap<&str, Vec<String>>,
    ) -> Vec<String> {
        let mut lines = Vec::new();
        for (src, targets) in deps {
            for dst in targets {
                let (a, b) = (&files[src], &files[dst]);
                if !a.is_empty() && !b.is_empty() && !share(a, b) {
                    lines.push(row(
                        "suspect edge",
                        &format!(
                            "{} depends on {}, and they name no file in common",
                            self.short(src),
                            self.short(dst)
                        ),
                    ));
                }
            }
        }
        lines
    }

    fn nameless(&self, live: &[&Ticket], files: &HashMap<&str, Vec<String>>) -> Option<String> {
        let ids: Vec<&str> = live
            .iter()
            .map(|ticket| ticket.id.as_str())
            .filter(|id| files[id].is_empty())
            .collect();
        let names: Vec<String> = ids.iter().map(|id| self.short(id)).collect();
        let verb = if ids.len() == 1 { "names" } else { "name" };
        (!ids.is_empty()).then(|| {
            row(
                "no files",
                &format!("{} {verb} no files to read", names.join(", ")),
            )
        })
    }

    /// A `lane:` group whose tickets are not one chain, where each needs the one before.
    fn lanes(&self, live: &[&Ticket], deps: &BTreeMap<&str, Vec<&str>>) -> Vec<String> {
        let mut by_label: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for ticket in live {
            for label in ticket.labels.iter().filter(|l| l.starts_with("lane:")) {
                by_label.entry(label).or_default().push(ticket.id.as_str());
            }
        }
        let mut lines = Vec::new();
        for (label, members) in by_label {
            let ordered = members.iter().enumerate().all(|(i, a)| {
                members[i + 1..]
                    .iter()
                    .all(|b| reaches(a, b, deps) || reaches(b, a, deps))
            });
            if ordered {
                continue;
            }
            let ending = if members.len() == 2 {
                "which do not depend on each other"
            } else {
                "which are not one chain"
            };
            lines.push(row(
                "lane",
                &format!("{label} holds {}, {ending}", self.list(&members, "and")),
            ));
        }
        lines
    }

    /// A new name that this plan and another both claim, so two tickets would each add it.
    fn claimed_twice(&self) -> Vec<String> {
        self.plan
            .overlaps
            .iter()
            .map(|overlap| {
                row(
                    "claimed twice",
                    &format!(
                        "{} is new in the designs of both {} and {}, and neither depends on the other",
                        overlap.name,
                        self.short(overlap.own.as_str()),
                        self.short(overlap.other.as_str())
                    ),
                )
            })
            .collect()
    }

    /// Reports pins that name a machine or provider the fleet does not know.
    fn unplaceable(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for pin in &self.plan.missing {
            for (name, heading) in [(&pin.machine, "no machine"), (&pin.provider, "no provider")] {
                if let Some(name) = name {
                    lines.push(row(
                        heading,
                        &format!(
                            "{} is pinned to {name}, which the fleet does not know",
                            self.short(pin.ticket.as_str())
                        ),
                    ));
                }
            }
        }
        lines
    }

    /// A dependency on a ticket that has children, which holds the dependent until every
    /// child closes.
    fn epic_edges(&self) -> Vec<String> {
        self.plan
            .epic_edges
            .iter()
            .map(|edge| {
                row(
                    "epic edge",
                    &format!(
                        "{} depends on the epic {}; depend on the ticket that needs its result",
                        self.short(edge.src.as_str()),
                        self.short(edge.dst.as_str())
                    ),
                )
            })
            .collect()
    }

    /// A ticket labeled `report` that others depend on. A report is read, never built on.
    fn reports(&self, live: &[&Ticket]) -> Vec<String> {
        let mut lines = Vec::new();
        for ticket in live
            .iter()
            .filter(|t| t.labels.iter().any(|l| l == "report"))
        {
            let dependents: Vec<&str> = self
                .plan
                .edges
                .iter()
                .filter(|edge| edge.dst == ticket.id)
                .map(|edge| edge.src.as_str())
                .collect();
            if !dependents.is_empty() {
                lines.push(row(
                    "report",
                    &format!(
                        "{} is labeled report, and {} depend on it",
                        self.short(ticket.id.as_str()),
                        self.list(&dependents, "and")
                    ),
                ));
            }
        }
        lines
    }

    /// A ticket whose parent is not the one its ID was made under, when that one is an epic
    /// that is still open.
    fn moved_in(&self, live: &[&Ticket]) -> Vec<String> {
        let mut lines = Vec::new();
        for ticket in live {
            let Some(origin) = ticket.id.parent() else {
                continue;
            };
            if ticket.parent.as_ref() != Some(&origin) && self.plan.origins.contains(&origin) {
                lines.push(row(
                    "moved in",
                    &format!(
                        "{} was moved in from the open epic {}",
                        self.short(ticket.id.as_str()),
                        self.short(origin.as_str())
                    ),
                ));
            }
        }
        lines
    }
}

fn row(label: &str, text: &str) -> String {
    format!("{label:<LABEL_WIDTH$}{text}")
}

/// The longest chain ending at `id`, listed from `id` back to the ticket that needs nothing.
fn longest<'a>(
    id: &'a str,
    deps: &BTreeMap<&'a str, Vec<&'a str>>,
    best: &mut HashMap<&'a str, Vec<&'a str>>,
    visiting: &mut HashSet<&'a str>,
) -> Vec<&'a str> {
    if let Some(found) = best.get(id) {
        return found.clone();
    }
    // A cycle cannot make the walk loop forever.
    if !visiting.insert(id) {
        return vec![id];
    }
    let mut chain = vec![id];
    for dep in deps.get(id).into_iter().flatten() {
        let mut candidate = vec![id];
        candidate.extend(longest(dep, deps, best, visiting));
        if candidate.len() > chain.len() {
            chain = candidate;
        }
    }
    visiting.remove(id);
    best.insert(id, chain.clone());
    chain
}

/// Whether `from` depends on `to`, directly or through other tickets.
fn reaches(from: &str, to: &str, deps: &BTreeMap<&str, Vec<&str>>) -> bool {
    let mut seen = HashSet::new();
    let mut stack = vec![from];
    while let Some(id) = stack.pop() {
        for dep in deps.get(id).into_iter().flatten() {
            if *dep == to {
                return true;
            }
            if seen.insert(*dep) {
                stack.push(dep);
            }
        }
    }
    false
}

/// The paths a ticket names: backticked text without spaces that has a directory or an
/// extension, with a trailing `:line` removed, and the paths on a `Files:` line (see
/// [`named_files`]).
fn paths(ticket: &Ticket) -> Vec<String> {
    let mut found = Vec::new();
    for text in [&ticket.body, &ticket.design] {
        for (i, span) in text.split('`').enumerate() {
            if i % 2 == 1
                && let Some(path) = as_path(span)
            {
                found.push(path);
            }
        }
        found.extend(named_files(text));
    }
    found.sort();
    found.dedup();
    found
}

/// The named paths as the repository holds them, and the paths of files, with a directory, that
/// it does not hold. A path is kept as written when it is a tracked file, a directory that holds one,
/// or something on disk under the root (such as a file behind a tracked symbolic link), or when
/// several tracked files end in it; a short path that one tracked file ends in becomes that
/// file's path. A plain name the repository does not hold, such as `ticket.body`, is dropped,
/// since it is more likely code than a file. A path holding a pattern, a placeholder or a
/// variable (`*`, `<target>`, `$CACHE`) is kept but never reported. With the repository
/// unknown, every path is kept as written.
fn resolve(named: &[String], repository: Option<&Repository>) -> (Vec<String>, Vec<String>) {
    let Some(Repository { root, tracked }) = repository else {
        return (named.to_vec(), Vec::new());
    };
    let mut found = Vec::new();
    let mut absent = Vec::new();
    for path in named {
        let directory = format!("{path}/");
        let suffix = format!("/{path}");
        let literal = !path.contains(['*', '?', '<', '>', '{', '$', '~']);
        if !literal || tracked.iter().any(|t| t.starts_with(&directory)) || root.join(path).exists()
        {
            found.push(path.clone());
        } else if let Some(file) = resolve_named_file(path, tracked) {
            found.push(file);
        } else if tracked.iter().any(|t| t.ends_with(&suffix)) {
            found.push(path.clone());
        } else if path.contains('/') {
            found.push(path.clone());
            // Only a path that looks like a file is reported: one without an extension, such
            // as `origin/staging`, is as likely a branch or an ignored folder.
            let file = path
                .rsplit('/')
                .next()
                .and_then(|name| name.rsplit_once('.'));
            if file.is_some_and(|(stem, extension)| {
                !stem.trim_matches('.').is_empty()
                    && !extension.is_empty()
                    && extension.chars().all(char::is_alphanumeric)
            }) {
                absent.push(path.clone());
            }
        }
    }
    found.sort();
    found.dedup();
    (found, absent)
}

fn as_path(span: &str) -> Option<String> {
    let span = span.split(':').next().unwrap_or_default();
    let span = span.trim_end_matches(['*', '/']);
    let plain = !span.is_empty()
        && !span.starts_with('-')
        && span
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "/._-+".contains(c));
    let extension = span
        .rsplit_once('.')
        .is_some_and(|(stem, ext)| !stem.is_empty() && (1..=5).contains(&ext.len()));
    (plain && (span.contains('/') || extension)).then(|| span.to_owned())
}

/// Whether any path of `a` is a path of `b`, or a directory holding it, or the reverse.
fn share(a: &[String], b: &[String]) -> bool {
    a.iter().any(|x| {
        b.iter()
            .any(|y| x == y || y.starts_with(&format!("{x}/")) || x.starts_with(&format!("{y}/")))
    })
}

#[cfg(test)]
mod tests;
