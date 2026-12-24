// Generated from the card store by `just card header`: notes go below the end marker.
//! Aisling Leprechaun {G}
//! Creature — Faerie, 1/1
//!
//! Whenever this creature blocks or becomes blocked by a creature, that creature becomes green.
//! (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (unread a5b24e060040, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AislingLeprechaun
    .abilities(&[Ability::triggered(
        &const { Trigger::blocks_or_becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
    )
    .effect(&modify(
        Objects::TriggeredOn,
        &[Modification::SetColors(Colors::GREEN)],
        Duration::Indefinite,
    ))])
    .card();
