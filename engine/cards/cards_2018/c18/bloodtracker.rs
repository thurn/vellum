// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodtracker {3}{B}
//! Creature — Vampire Wizard, 2/2
//!
//! Flying
//! {B}, Pay 2 life: Put a +1/+1 counter on this creature.
//! When this creature leaves the battlefield, draw a card for each +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bloodtracker
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::Life(2)])).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&Trigger::LEAVES).effect(&Effect::Draw {
            player: you(),
            count: Amount::Counters(Objects::This, CounterKind::PlusOne),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
