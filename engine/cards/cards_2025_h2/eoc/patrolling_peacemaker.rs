// Generated from the card store by `just card header`: notes go below the end marker.
//! Patrolling Peacemaker {2}{W}
//! Artifact Creature — Robot Soldier, 0/0
//!
//! This creature enters with two +1/+1 counters on it.
//! Whenever an opponent commits a crime, proliferate. (They commit a crime if they target an
//! opponent, anything an opponent controls, and/or cards in an opponent's graveyard. To
//! proliferate, you choose any number of permanents and/or players, then give each another counter
//! of each kind already there.)
// End of the generated card header.
// Provisional (unread c9faf6e75d43, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatrollingPeacemaker
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::triggered(&const { Trigger::commits_crime(each_opponent()) })
            .effect(&Effect::Proliferate),
    ])
    .card();
