// Generated from the card store by `just card header`: notes go below the end marker.
//! Monk of the Open Hand {W}
//! Creature — Elf Monk, 1/1
//!
//! Flurry of Blows — Whenever you cast your second spell each turn, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread c679cb93aa3a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MonkOfTheOpenHand
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .flavor_words(&[FlavorWord::new(0, "Flurry of Blows")])
    .card();
