//! Starting permanents that can pay a spell's additional costs.

use std::collections::BTreeMap;

use vellum_card::{CardDef, CostAction, CostPart, Filter, Measure, Zone};
use vellum_scenario::{P0, Permanent};

use super::{Wanted, ask, permanent_card, pick_printed};
use crate::derive::candidates::Candidates;

/// A permanent of player 0's that `filter` accepts.
fn payment(filter: Filter) -> Wanted {
    Wanted {
        meets: Some(filter),
        misses: None,
        types: None,
        seat: P0,
        zone: Zone::Battlefield,
    }
}

/// Give each return cost a payment that a name-based script can select. Copies of a basic
/// land may stop being interchangeable after a lead spell taps one of them. A second name
/// also lets the generator exercise different payments when the copies are interchangeable.
pub(in crate::derive::position) fn add_return_costs(def: &CardDef, board: &mut Vec<Permanent>) {
    let parts = def.faces.iter().flat_map(|face| {
        face.additional_cost
            .iter()
            .chain(face.casting.iter().flat_map(|option| option.parts()))
    });
    for part in parts {
        let CostPart::Chosen(CostAction::ReturnToHand | CostAction::BeamUp { .. }, chosen) = part
        else {
            continue;
        };
        let payment = payment(chosen.filter);
        let mut counts = BTreeMap::new();
        for &permanent in board.iter().filter(|p| p.card != def.name) {
            if let Some(card) = permanent_card(def, permanent)
                && payment.accepts(permanent, card.face(permanent.face))
            {
                *counts.entry(permanent.card).or_insert(0) += 1;
            }
        }
        let needed = 2_usize
            .saturating_sub(counts.len())
            .max(usize::from(!counts.values().any(|&count| count == 1)));
        for _ in 0..needed {
            let used = |name: &str| board.iter().any(|p| p.card == name);
            // A name the opponent's permanents share would leave a spell that targets either
            // player's creature with no target a script can name.
            let shared = |name: &str| {
                used(name)
                    || super::super::OPPONENT_PERMANENTS
                        .iter()
                        .any(|p| p.card == name)
            };
            let Some((permanent, _)) = pick_printed(def, &shared, true, payment)
                .or_else(|| pick_printed(def, &used, true, payment))
            else {
                break;
            };
            board.push(permanent);
        }
    }
}

/// Supply enough distinct permanents for a spell that costs several sacrifices.
pub(in crate::derive::position) fn add_counted_sacrifices(
    def: &CardDef,
    board: &mut Vec<Permanent>,
) {
    add_counted_action(def, board, CostAction::Sacrifice);
}

/// Supply enough distinct untapped permanents for a spell that costs tapping several permanents.
pub(in crate::derive::position) fn add_counted_taps(def: &CardDef, board: &mut Vec<Permanent>) {
    add_counted_action(def, board, CostAction::Tap);
}

fn add_counted_action(def: &CardDef, board: &mut Vec<Permanent>, action: CostAction) {
    for part in def.faces.iter().flat_map(|face| face.additional_cost) {
        let CostPart::Chosen(part_action, chosen) = part else {
            continue;
        };
        if *part_action != action {
            continue;
        }
        let Measure::Count(count @ 2..) = chosen.measure else {
            continue;
        };
        let payment = payment(chosen.filter);
        let present = board
            .iter()
            .copied()
            .filter(|&p| {
                permanent_card(def, p).is_some_and(|card| payment.accepts(p, card.face(p.face)))
            })
            .count();
        for _ in present..usize::from(count) {
            let used = |name: &str| {
                board.iter().any(|p| p.card == name)
                    || super::super::OPPONENT_PERMANENTS
                        .iter()
                        .any(|p| p.card == name)
            };
            let Some((permanent, _)) = pick_printed(def, &used, true, payment) else {
                break;
            };
            board.push(permanent);
        }
    }
}

/// Supply one exiled card owned by P0 for each target of `def` that aims at an exiled card.
pub(in crate::derive::position) fn exiled_targets(def: &CardDef) -> Vec<&'static str> {
    static ALL_CARDS: std::sync::OnceLock<Candidates> = std::sync::OnceLock::new();
    let mut out = Vec::new();
    for (filter, zone, _) in super::target_filters(def) {
        if zone != Zone::Exile {
            continue;
        }
        let cards = ALL_CARDS.get_or_init(|| {
            let mut list: Vec<&'static CardDef> = crate::derive::partner_cards()
                .iter()
                .chain(crate::CARDS.from_store())
                .copied()
                .collect();
            list.sort_by_key(|card| {
                let face = card.front();
                (face.abilities.len(), face.cost.mana_value(), card.name)
            });
            Candidates::new(list)
        });
        let found = cards
            .accepted(ask(cards, filter, P0, Zone::Exile, false))
            .find(|card| card.name != def.name && !out.contains(&card.name));
        if let Some(card) = found {
            out.push(card.name);
        }
    }
    out
}
