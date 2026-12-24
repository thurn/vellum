// Generated from the card store by `just card header`: notes go below the end marker.
//! Hate Weaver {1}{B}
//! Creature — Zombie Wizard, 2/1
//!
//! {2}: Target blue or red creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 3a3d3607bfff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HateWeaver
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)]),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::RED)]),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
