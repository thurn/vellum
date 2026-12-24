// Generated from the card store by `just card header`: notes go below the end marker.
//! Grandmother Sengir {4}{B}
//! Legendary Creature — Human Wizard, 3/3
//!
//! {1}{B}, {T}: Target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread c8269fb58770, rulings, ui): `just set debt` says what is left to settle.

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
