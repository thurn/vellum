// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Beaver {3}{G}
//! Creature — Beaver Mount, 4/4
//!
//! Vigilance
//! Whenever this creature attacks while saddled, put a +1/+1 counter on target creature that
//! saddled it this turn.
//! Saddle 3 (Tap any number of other creatures you control with total power 3 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature that saddled it this turn".
const RIDER: TargetSpec = TargetSpec::permanent(Filter::All(&[
    creature(),
    Filter::CrewedOrSaddledThisThisTurn,
]));

pub static CARD: CardDef = Printed::GiantBeaver
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Trigger::ATTACKS
            .while_(&Condition::Is(Objects::This, Filter::Saddled))
            .target(&RIDER)
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::saddle(3),
    ])
    .card();
