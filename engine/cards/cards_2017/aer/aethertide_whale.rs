// Generated from the card store by `just card header`: notes go below the end marker.
//! Aethertide Whale {4}{U}{U}
//! Creature — Whale, 6/4
//!
//! Flying
//! When this creature enters, you get six {E} (energy counters).
//! Pay {E}{E}{E}{E}: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AethertideWhale
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 6)),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            4,
        )]))
        .effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
