// Generated from the card store by `just card header`: notes go below the end marker.
//! Void Stalker {1}{U}
//! Creature — Elemental, 2/1
//!
//! {2}{U}, {T}: Put this creature and target creature on top of their owners' libraries, then those
//! players shuffle their libraries.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOTH: Objects = Objects::And(&this(), &target());

pub static CARD: CardDef = Printed::VoidStalker
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&shuffle_into(Players::OwnerOf(BOTH), BOTH)),
    ])
    .card();
