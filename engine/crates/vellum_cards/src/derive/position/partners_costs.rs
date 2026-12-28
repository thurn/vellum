//! Starting permanents that can pay a spell's additional costs.

use std::collections::BTreeMap;

use vellum_card::{CardDef, CostAction, CostPart, Face, Measure, Zone};
use vellum_scenario::{P0, Permanent};

use super::{matches, permanent_card, pick, printed};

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
        let eligible = |&(permanent, face): &(Permanent, &Face)| {
            matches(chosen.filter, P0, &|part| {
                printed(part, permanent, face, Zone::Battlefield)
            }) == Some(true)
        };
        let mut counts = BTreeMap::new();
        for &permanent in board.iter().filter(|p| p.card != def.name) {
            if let Some(card) = permanent_card(def, permanent)
                && eligible(&(permanent, card.face(permanent.face)))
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
            let Some((permanent, _)) =
                pick(def, &shared, true, eligible).or_else(|| pick(def, &used, true, eligible))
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
        let eligible = |&(permanent, face): &(Permanent, &Face)| {
            matches(chosen.filter, P0, &|part| {
                printed(part, permanent, face, Zone::Battlefield)
            }) == Some(true)
        };
        let present = board
            .iter()
            .copied()
            .filter(|&p| {
                permanent_card(def, p).is_some_and(|card| eligible(&(p, card.face(p.face))))
            })
            .count();
        for _ in present..usize::from(count) {
            let used = |name: &str| {
                board.iter().any(|p| p.card == name)
                    || super::super::OPPONENT_PERMANENTS
                        .iter()
                        .any(|p| p.card == name)
            };
            let Some((permanent, _)) = pick(def, &used, true, eligible) else {
                break;
            };
            board.push(permanent);
        }
    }
}

/// Supply one exiled card owned by P0 for each target of `def` that aims at an exiled card.
pub(in crate::derive::position) fn exiled_targets(def: &CardDef) -> Vec<&'static str> {
    static ALL_CARDS: std::sync::OnceLock<Vec<&'static CardDef>> = std::sync::OnceLock::new();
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
            list
        });
        let found = cards.iter().copied().find(|card| {
            card.name != def.name
                && !out.contains(&card.name)
                && matches(filter, P0, &|part| {
                    printed(part, Permanent::new(card.name), card.front(), Zone::Exile)
                }) == Some(true)
        });
        if let Some(card) = found {
            out.push(card.name);
        }
    }
    out
}
