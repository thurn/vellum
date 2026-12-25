// Generated from the card store by `just card header`: notes go below the end marker.
//! Spoils of Adventure {4}{W}{U}
//! Instant
//!
//! This spell costs {1} less to cast for each creature in your party. (Your party consists of up to
//! one each of Cleric, Rogue, Warrior, and Wizard.)
//! You gain 3 life and draw three cards.
// End of the generated card header.
// Provisional (unread 38aceeaad310, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpoilsOfAdventure
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Party(Players::You)),
        ))
        .on_the_stack(),
        Ability::spell().effect(&sequence(&[gain_life(you(), 3), draw(you(), 3)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
