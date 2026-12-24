// Generated from the card store by `just card header`: notes go below the end marker.
//! Poised Practitioner {2}{W}
//! Creature — Human Monk, 2/3
//!
//! Flurry — Whenever you cast your second spell each turn, put a +1/+1 counter on this creature.
//! Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PoisedPractitioner
    .abilities(&[Ability::triggered(
        &Trigger::casts(you(), Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        scry(you(), 1),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Flurry")])
    .card();
