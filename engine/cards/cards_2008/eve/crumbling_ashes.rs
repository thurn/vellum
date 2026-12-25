// Generated from the card store by `just card header`: notes go below the end marker.
//! Crumbling Ashes {1}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, destroy target creature with a -1/-1 counter on it.
// End of the generated card header.
// Provisional (unread 444e9b9ed971, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrumblingAshes
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    with_counter(CounterKind::MinusOne),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
