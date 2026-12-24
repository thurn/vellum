// Generated from the card store by `just card header`: notes go below the end marker.
//! Gigantomancer {7}{G}
//! Creature — Human Shaman, 1/1
//!
//! {1}: Target creature you control has base power and toughness 7/7 until end of turn.
// End of the generated card header.
// Phase draft 53fa0b30613b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gigantomancer
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::SetBasePt(
                &Amount::Fixed(7),
                &Amount::Fixed(7),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
