// Generated from the card store by `just card header`: notes go below the end marker.
//! Sootstoke Kindler {1}{B/R}
//! Creature — Elemental Shaman, 1/1
//!
//! Haste
//! {T}: Target black or red creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 356fa133c5fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SootstokeKindler
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::BLACK),
                ]),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::RED)]),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
