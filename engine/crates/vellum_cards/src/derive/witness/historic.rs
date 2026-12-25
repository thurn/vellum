//! Witnesses for "historic" (CR 700.6) of a card in a graveyard or a library: one position for
//! each of its three parts, whose graveyard and library have a card with that part alone on top.
//! A mutant that lost a part finds nothing to take there.

use std::cell::Cell;

use vellum_card::{Filter, Node, TargetKind};
use vellum_engine::card::{Ability, CardDef, Effect};

use super::Witness;
use crate::derive::position::partners;

/// The filter of a dig or a graveyard target of `def` that names "historic".
fn card_filter(def: &'static CardDef) -> Option<Filter> {
    let abilities = || (def.faces.iter()).flat_map(|face| face.abilities.iter().chain(face.grants));
    let found = Cell::new(None);
    for target in abilities().flat_map(Ability::targets) {
        if target.kind == TargetKind::GraveyardCard && partners::names_historic(target.filter) {
            found.set(Some(target.filter));
        }
    }
    for effect in abilities().flat_map(Ability::data_effects) {
        effect.any(&|instruction| {
            if matches!(instruction, Effect::Dig { .. }) {
                instruction.walk(&mut |node| {
                    if let Node::Filter(filter) = node
                        && partners::names_historic(*filter)
                    {
                        found.set(Some(*filter));
                    }
                });
            }
            false
        });
    }
    found.get()
}

/// The witnesses, appended in `followed` so that earlier scenario numbers stay put.
pub(super) fn late_historic_witnesses(def: &'static CardDef) -> Vec<&'static Witness> {
    let Some(filter) = card_filter(def) else {
        return Vec::new();
    };
    (partners::historic_cards(def, filter).into_iter())
        .map(|card| {
            let top: &'static [&'static str] = Vec::leak(vec![card]);
            &*Box::leak(Box::new(Witness {
                words: "with a card that has one part of historic",
                mine: &[],
                theirs: &[],
                hand: &[],
                theirs_graveyard: &[],
                mine_graveyard: top,
                mine_library: top,
                prelude: &[],
            }))
        })
        .collect()
}
