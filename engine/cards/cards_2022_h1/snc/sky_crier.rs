// Generated from the card store by `just card header`: notes go below the end marker.
//! Sky Crier {1}{W}
//! Creature — Bird Citizen, 1/1
//!
//! Flying, lifelink
//! {3}{W}: You and target opponent each draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyCrier
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{W}")))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[draw(you(), 1), draw(target_player(), 1)]))])
    .card();
