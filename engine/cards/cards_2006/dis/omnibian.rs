// Generated from the card store by `just card header`: notes go below the end marker.
//! Omnibian {1}{G}{G}{U}
//! Creature — Frog, 3/3
//!
//! {T}: Target creature becomes a Frog with base power and toughness 3/3 until end of turn.
// End of the generated card header.
// Provisional (unread 660ff2c6477e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Omnibian
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::AddTypes(Types::CREATURE),
                Modification::SetSubtype(Subtype::Frog),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
