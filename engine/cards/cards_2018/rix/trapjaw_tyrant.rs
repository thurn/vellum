// Generated from the card store by `just card header`: notes go below the end marker.
//! Trapjaw Tyrant {3}{W}{W}
//! Creature — Dinosaur, 5/5
//!
//! Enrage — Whenever this creature is dealt damage, exile target creature an opponent controls
//! until this creature leaves the battlefield.
// End of the generated card header.
// Provisional (unread 7f1d76e3c90b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrapjawTyrant
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&exile_until_this_leaves(target()))])
    .card();
