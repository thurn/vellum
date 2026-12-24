// Generated from the card store by `just card header`: notes go below the end marker.
//! Staunch-Hearted Warrior {3}{G}
//! Creature — Human Warrior, 2/2
//!
//! Heroic — Whenever you cast a spell that targets this creature, put two +1/+1 counters on this
//! creature.
// End of the generated card header.
// Provisional (unread c7d52eac0dde, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StaunchHeartedWarrior
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ])
    .card();
