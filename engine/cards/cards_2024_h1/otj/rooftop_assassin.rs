// Generated from the card store by `just card header`: notes go below the end marker.
//! Rooftop Assassin {3}{B}
//! Creature — Vampire Assassin, 2/2
//!
//! Flash
//! Flying, lifelink
//! When this creature enters, destroy target creature an opponent controls that was dealt damage
//! this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RooftopAssassin
    .keywords(
        Keywords::FLASH
            .union(Keywords::FLYING)
            .union(Keywords::LIFELINK),
    )
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::DealtDamageThisTurn,
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
