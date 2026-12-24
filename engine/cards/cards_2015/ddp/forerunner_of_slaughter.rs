// Generated from the card store by `just card header`: notes go below the end marker.
//! Forerunner of Slaughter {B}{R}
//! Creature — Eldrazi Drone, 3/2
//!
//! Devoid (This card has no color.)
//! {1}: Target colorless creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 09180fe6b7a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForerunnerOfSlaughter
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colorless]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
