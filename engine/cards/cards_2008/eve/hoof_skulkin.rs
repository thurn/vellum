// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoof Skulkin {3}
//! Artifact Creature — Scarecrow, 2/2
//!
//! {3}: Target green creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 200cfe1b69fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoofSkulkin
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
