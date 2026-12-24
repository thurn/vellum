// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone Haven Medic {1}{W}
//! Creature — Kor Cleric, 1/3
//!
//! {W}, {T}: You gain 1 life.
// End of the generated card header.
// Provisional (unread 4a80dc99dc41, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneHavenMedic
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP])).effect(&gain_life(you(), 1))
    ])
    .card();
