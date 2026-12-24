// Generated from the card store by `just card header`: notes go below the end marker.
//! Mage Tower Referee {2}
//! Artifact Creature — Construct, 2/1
//!
//! Whenever you cast a multicolored spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 1c68e4f91c72, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MageTowerReferee
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
