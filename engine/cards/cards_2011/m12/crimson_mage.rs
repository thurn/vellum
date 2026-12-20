// Generated from the card store by `just card header`: notes go below the end marker.
//! Crimson Mage {1}{R}
//! Creature — Human Shaman, 2/1
//!
//! {R}: Target creature you control gains haste until end of turn. (It can attack and {T} this
//! turn.)
// End of the generated card header.
// Phase draft 44f09f91f766: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrimsonMage
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
