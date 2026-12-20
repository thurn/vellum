// Generated from the card store by `just card header`: notes go below the end marker.
//! Grandmother Sengir {4}{B}
//! Legendary Creature — Human Wizard, 3/3
//!
//! {1}{B}, {T}: Target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Phase draft c8269fb58770: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrandmotherSengir
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
