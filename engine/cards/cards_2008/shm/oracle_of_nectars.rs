// Generated from the card store by `just card header`: notes go below the end marker.
//! Oracle of Nectars {2}{G/W}
//! Creature — Elf Cleric, 2/2
//!
//! {X}, {T}: You gain X life.
// End of the generated card header.
// Provisional (unread a1b3fb377907, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OracleOfNectars
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP])).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::X,
        }),
    ])
    .card();
