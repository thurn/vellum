// Generated from the card store by `just card header`: notes go below the end marker.
//! Gigantomancer {7}{G}
//! Creature — Human Shaman, 1/1
//!
//! {1}: Target creature you control has base power and toughness 7/7 until end of turn.
// End of the generated card header.
// Provisional (unread 53fa0b30613b, rulings, ui): `just set debt` says what is left to settle.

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
