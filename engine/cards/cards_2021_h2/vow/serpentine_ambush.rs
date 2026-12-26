// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpentine Ambush {1}{U}
//! Instant
//!
//! Until end of turn, target creature becomes a blue Serpent with base power and toughness 5/5.
// End of the generated card header.
// Provisional (unread b7fd8f597f8a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerpentineAmbush
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                Modification::SetColors(Colors::BLUE),
                Modification::AddTypes(Types::CREATURE),
                Modification::SetSubtype(Subtype::Serpent),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
