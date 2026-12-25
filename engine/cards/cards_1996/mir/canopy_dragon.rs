// Generated from the card store by `just card header`: notes go below the end marker.
//! Canopy Dragon {4}{G}{G}
//! Creature — Dragon, 4/4
//!
//! Trample
//! {1}{G}: This creature gains flying and loses trample until end of turn.
// End of the generated card header.
// Provisional (unread e79a5c4c51c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CanopyDragon
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&modify(
            this(),
            &[
                Modification::AddKeywords(Keywords::FLYING),
                Modification::LoseKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
