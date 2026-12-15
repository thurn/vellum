use std::collections::{BTreeMap, BTreeSet};

use ignite_core::tipround::shared::train::{BranchDisposition, LandingGroup};
use ignite_core::{ids::Commit, time::Timestamp};
use ignite_store::hub::train::delivery_history;
use rusqlite::Connection;

use super::{Promotion, Ticket, Work};

pub(super) struct Delivery {
    pub start: Timestamp,
    pub end: Option<Timestamp>,
    pub replacement: Option<String>,
}

pub(super) struct Landing {
    pub group: LandingGroup,
    pub first_cut: Timestamp,
    pub first_withdrawal: Option<Timestamp>,
    pub deliveries: Vec<Delivery>,
}

#[derive(Default)]
pub(super) struct History {
    pub landings: BTreeMap<String, Landing>,
    pub copies: BTreeMap<String, Timestamp>,
    pub train_prefixes: BTreeSet<String>,
}

impl History {
    pub(super) fn apply(
        &self,
        work: &mut Work,
        promotions: &BTreeMap<String, Promotion>,
        tickets: &BTreeMap<&str, &Ticket>,
        start: Timestamp,
    ) {
        for landing in self.landings.values() {
            let product = |sha: &str| promotions.get(sha).and_then(|p| p.product);
            // The frozen acceptance identifies planned work when the promotion did
            // not classify its files. The commit count still requires a classification.
            let is_product = landing.group.commits.iter().any(|sha| {
                !self.copies.contains_key(sha.as_str()) && product(sha.as_str()) != Some(false)
            });
            let mut qualifies = false;
            for (id, acceptance) in &landing.group.tickets {
                let Some(key) = acceptance else { continue };
                let Some(ticket) = tickets.get(id.as_str()) else {
                    continue;
                };
                qualifies = true;
                let group = work.groups.entry(key.clone()).or_default();
                group
                    .weights
                    .entry(id.to_string())
                    .or_insert(ticket.frozen_weight);
                let member = group.members.entry(id.to_string()).or_default();
                if is_product {
                    let accepted = landing.group.accepted_at;
                    member.pending_since =
                        Some(member.pending_since.map_or(accepted, |at| at.min(accepted)));
                }
                for delivery in &landing.deliveries {
                    member.intervals.push((delivery.start, delivery.end));
                    member.current |= delivery.end.is_none();
                    member
                        .commits
                        .extend(landing.group.commits.iter().map(ToString::to_string));
                    member.commits.extend(delivery.replacement.clone());
                    group.product |= is_product;
                }
            }
            if qualifies && landing.deliveries.first().is_some_and(|d| d.start >= start) {
                for sha in landing.group.commits.iter().map(Commit::as_str) {
                    if !self.copies.contains_key(sha)
                        && product(sha) == Some(true)
                        && promotions
                            .get(sha)
                            .is_none_or(|p| p.at >= landing.first_cut)
                    {
                        work.raw.insert(sha.to_owned());
                    }
                }
            }
        }
    }

    pub fn read(conn: &Connection, now: Timestamp) -> ignite_store::Result<Self> {
        let history = delivery_history(conn)?;
        let mut view = Self::default();
        for (cut, groups) in history.groups.values() {
            for group in groups {
                view.landings
                    .entry(group.receipt.to_string())
                    .or_insert_with(|| Landing {
                        group: group.clone(),
                        first_cut: *cut,
                        first_withdrawal: None,
                        deliveries: Vec::new(),
                    });
            }
        }
        let sealed_decisions = history
            .shipments
            .iter()
            .flat_map(|s| s.decisions.iter().map(|e| &e.disposition));
        for decision in history.dispositions.iter().chain(sealed_decisions) {
            let Some(original) = view.landings.get(decision.source.as_str()) else {
                continue;
            };
            let staging_copy = match &decision.staging {
                BranchDisposition::Applied(commit) | BranchDisposition::Equivalent(commit) => {
                    Some(commit)
                }
                _ => None,
            };
            for copy in decision.verified_replacement.iter().chain(staging_copy) {
                if !original.group.commits.contains(copy) {
                    let cut = history.groups[&decision.pin.train].0;
                    view.copies.entry(copy.to_string()).or_insert(cut);
                }
            }
        }
        for (commit, at) in history.reconciliations {
            // A reconciliation effect has no receipt of its own.
            view.train_prefixes.insert(commit.to_string());
            view.copies.entry(commit.to_string()).or_insert(at);
        }
        view.landings.retain(|_, landing| {
            landing
                .group
                .commits
                .iter()
                .any(|sha| !view.copies.contains_key(sha.as_str()))
        });
        let mut withheld = BTreeSet::new();
        for shipment in history.shipments.into_iter().filter(|s| s.at <= now) {
            view.train_prefixes.insert(shipment.head.to_string());
            for entry in shipment.decisions {
                let d = entry.disposition;
                let Some(landing) = view.landings.get_mut(d.source.as_str()) else {
                    continue;
                };
                if !entry.excluded
                    && let Some(replacement) = d.verified_replacement
                {
                    withheld.remove(&d.source);
                    landing.ship(shipment.at, Some(replacement.to_string()));
                } else if entry.excluded
                    || matches!(
                        d.train,
                        BranchDisposition::Removed(_)
                            | BranchDisposition::Pending
                            | BranchDisposition::Adaptation(_)
                    )
                {
                    withheld.insert(d.source);
                    landing.first_withdrawal.get_or_insert(shipment.at);
                    if let Some(previous) = landing.deliveries.last_mut() {
                        previous.end.get_or_insert(shipment.at);
                    }
                }
            }
            if let Some((_, groups)) = history.groups.get(&shipment.train) {
                for group in groups {
                    if !withheld.contains(&group.receipt)
                        && let Some(landing) = view.landings.get_mut(group.receipt.as_str())
                    {
                        landing.ship(shipment.at, None);
                    }
                }
            }
        }
        Ok(view)
    }
}

impl Landing {
    fn ship(&mut self, at: Timestamp, replacement: Option<String>) {
        if self.deliveries.last().is_none_or(|d| d.end.is_some()) {
            self.deliveries.push(Delivery {
                start: at,
                end: None,
                replacement,
            });
        }
    }
}
