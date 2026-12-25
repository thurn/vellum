// Generated from the card store by `just card header`: notes go below the end marker.
//! Sygg, River Guide {W}{U}
//! Legendary Creature — Merfolk Wizard, 2/2
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! {1}{W}: Target Merfolk you control gains protection from the color of your choice until end of
//! turn.
// End of the generated card header.
// Provisional (unread 53bfe1e31f58, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SyggRiverGuide
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Merfolk),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddProtection(Protection::ChosenColor)],
            Duration::EndOfTurn,
        ))])
    .card();
