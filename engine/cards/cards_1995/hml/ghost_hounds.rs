// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost Hounds {1}{B}
//! Creature — Dog Spirit, 1/1
//!
//! Vigilance
//! Whenever this creature blocks or becomes blocked by a white creature, this creature gains first
//! strike until end of turn.
// End of the generated card header.
// Provisional (unread 19a85ab663b7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::blocks_or_becomes_blocked_by(
    &const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::WHITE),
        ])
    },
);

pub static CARD: CardDef = Printed::GhostHounds
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();
