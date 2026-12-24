// Generated from the card store by `just card header`: notes go below the end marker.
//! Smile at Death {3}{W}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, return up to two target creature cards with power 2 or less
//! from your graveyard to the battlefield. Put a +1/+1 counter on each of those creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmileAtDeath
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), power_at_most(2), yours()]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                add_counters(those(), CounterKind::PlusOne, 1),
            ])),
    ])
    .card();
