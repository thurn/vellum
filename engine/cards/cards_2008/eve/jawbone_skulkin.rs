// Generated from the card store by `just card header`: notes go below the end marker.
//! Jawbone Skulkin {1}
//! Artifact Creature — Scarecrow, 1/1
//!
//! {2}: Target red creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread a8df86d13a28, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JawboneSkulkin
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::RED)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
