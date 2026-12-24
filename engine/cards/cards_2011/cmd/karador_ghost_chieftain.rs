// Generated from the card store by `just card header`: notes go below the end marker.
//! Karador, Ghost Chieftain {5}{W}{B}{G}
//! Legendary Creature — Centaur Spirit, 3/4
//!
//! This spell costs {1} less to cast for each creature card in your graveyard.
//! Once during each of your turns, you may cast a creature spell from your graveyard.
// End of the generated card header.
// Provisional (unread f77785faacb2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KaradorGhostChieftain
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            ))),
        ))
        .on_the_stack(),
        Ability::cast_from_graveyard_each_turn(&Filter::Types(Types::CREATURE)),
    ])
    .card();
