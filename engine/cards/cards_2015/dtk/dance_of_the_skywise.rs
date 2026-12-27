// Generated from the card store by `just card header`: notes go below the end marker.
//! Dance of the Skywise {1}{U}
//! Instant
//!
//! Until end of turn, target creature you control becomes a blue Dragon Illusion with base power
//! and toughness 4/4, loses all abilities, and gains flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DanceOfTheSkywise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::SetColors(Colors::BLUE),
                Modification::SetSubtype(Subtype::Dragon),
                Modification::AddSubtype(Subtype::Illusion),
                Modification::LoseAllAbilities,
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
