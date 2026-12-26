// Generated from the card store by `just card header`: notes go below the end marker.
//! Taunting Kobold {R}
//! Creature — Kobold, 0/1
//!
//! Haste
//! Whenever this creature attacks, goad target creature an opponent controls. (Until your next
//! turn, that creature attacks each combat if able and attacks a player other than you if able.)
// End of the generated card header.
// Provisional (unread 6be068ce200a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TauntingKobold
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&goad(target()))])
    .card();
