// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspired Tethermage {2}{G}
//! Creature — Elf Warrior, 3/2
//!
//! Whenever you put one or more loyalty counters on a planeswalker, put a +1/+1 counter on this
//! creature.
//! {6}: Empower Jace 2. (Put two loyalty counters on a Jace token you control. If you don't control
//! one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a
//! card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LOYALTY_PUT: Trigger = Trigger::counters_put(
    Some(CounterKind::Loyalty),
    vellum_card::Subject::A(Filter::Types(Types::PLANESWALKER)),
)
.batched()
.whose(Players::You);

pub static CARD: CardDef = Printed::InspiredTethermage
    .abilities(&[
        Ability::triggered(&LOYALTY_PUT).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{6}"))).effect(&empower_jace(Amount::Fixed(2))),
    ])
    .card()
    .creating(&[&JACE_TOKEN]);
