// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakeclaw Gargantuan {2}{R}{G}{W}
//! Creature — Beast, 5/3
//!
//! {1}: Target creature with power 5 or greater gains first strike until end of turn.
// End of the generated card header.
// Phase draft d02519268e80: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakeclawGargantuan
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(5)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
