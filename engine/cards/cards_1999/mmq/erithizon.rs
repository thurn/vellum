// Generated from the card store by `just card header`: notes go below the end marker.
//! Erithizon {2}{G}{G}
//! Creature — Beast, 4/4
//!
//! Whenever this creature attacks, put a +1/+1 counter on target creature of defending player's
//! choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Erithizon
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::creature().chosen_by_carried_player())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
