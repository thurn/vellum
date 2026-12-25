// Generated from the card store by `just card header`: notes go below the end marker.
//! Stingblade Assassin {3}{B}
//! Creature — Faerie Assassin, 3/1
//!
//! Flash
//! Flying
//! When this creature enters, destroy target creature an opponent controls that was dealt damage
//! this turn.
// End of the generated card header.
// Provisional (unread 1fc3b67d6d70, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StingbladeAssassin
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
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
