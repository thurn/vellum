// Generated from the card store by `just card header`: notes go below the end marker.
//! Manticore {3}{B}
//! Creature — Manticore, 2/1
//!
//! Flash
//! Flying
//! Tail Spikes — When this creature enters, destroy target creature an opponent controls that was
//! dealt damage this turn.
// End of the generated card header.
// Provisional (unread e14d1f715173, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Manticore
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
    .flavor_words(&[FlavorWord::new(0, "Tail Spikes")])
    .card();
