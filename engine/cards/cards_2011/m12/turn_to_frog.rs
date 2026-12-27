// Generated from the card store by `just card header`: notes go below the end marker.
//! Turn to Frog {1}{U}
//! Instant
//!
//! Until end of turn, target creature loses all abilities and becomes a blue Frog with base power
//! and toughness 1/1.
// End of the generated card header.
// Provisional (unread 5a44d21e2fea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurnToFrog
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::LoseAllAbilities,
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                Modification::SetColors(Colors::BLUE),
                Modification::SetTypes(Types::CREATURE),
                Modification::SetSubtype(Subtype::Frog),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
