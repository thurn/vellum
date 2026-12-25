// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit Mascot {R}{W}
//! Creature — Spirit Ox, 2/2
//!
//! Whenever one or more cards leave your graveyard, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 1a9f9039bc18, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritMascot
    .abilities(&[Ability::triggered(
        &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
