// Generated from the card store by `just card header`: notes go below the end marker.
//! Brave-Kin Duo {W}
//! Creature — Rabbit Mouse, 1/1
//!
//! {1}, {T}: Target creature gets +1/+1 until end of turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 29dd459f2bd6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BraveKinDuo
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
