// Generated from the card store by `just card header`: notes go below the end marker.
//! Mordenkainen's Polymorph {1}{U}
//! Instant
//!
//! Until end of turn, target creature becomes a Dragon with base power and toughness 4/4 and gains
//! flying. (It loses all other creature types.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MordenkainensPolymorph
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::SetSubtype(Subtype::Dragon),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
