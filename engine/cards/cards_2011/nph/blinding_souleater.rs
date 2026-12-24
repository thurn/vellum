// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinding Souleater {3}
//! Artifact Creature — Phyrexian Cleric, 1/3
//!
//! {W/P}, {T}: Tap target creature. ({W/P} can be paid with either {W} or 2 life.)
// End of the generated card header.
// Provisional (unread 5b5bbdd6340b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindingSouleater
    .abilities(&[
        Ability::activated(Cost::of(mana("{W/P}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
