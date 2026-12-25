// Generated from the card store by `just card header`: notes go below the end marker.
//! Oceanus Dragon {4}{U}{U}
//! Creature — Dragon, 3/5
//!
//! Flying
//! When this creature enters, tap target creature an opponent controls. Goad it. (Until your next
//! turn, that creature attacks each combat if able and attacks a player other than you if able.)
// End of the generated card header.
// Provisional (unread af229d2f91ff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OceanusDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[Effect::Tap(target()), goad(target())]))])
    .card();
