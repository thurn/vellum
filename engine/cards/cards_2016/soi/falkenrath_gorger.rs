// Generated from the card store by `just card header`: notes go below the end marker.
//! Falkenrath Gorger {R}
//! Creature — Vampire Berserker, 2/1
//!
//! Each Vampire creature card you own that isn't on the battlefield has madness. The madness cost
//! is equal to its mana cost. (If you discard a card with madness, discard it into exile. When you
//! do, cast it for its madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalkenrathGorger
    .abilities(&[Ability::rule_change(&RuleChange::cards_have_madness(
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Vampire),
        ]),
    ))])
    .card();
