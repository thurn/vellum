// Generated from the card store by `just card header`: notes go below the end marker.
//! Ceta Disciple {U}
//! Creature — Merfolk Wizard, 1/1
//!
//! {R}, {T}: Target creature gets +2/+0 until end of turn.
//! {G}, {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 2ed1ffbdc4d8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CetaDisciple
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            )),
        Ability::mana(
            Cost::of(mana("{G}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
