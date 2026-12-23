// Generated from the card store by `just card header`: notes go below the end marker.
//! Momo, Playful Pet {W}
//! Legendary Creature — Lemur Bat Ally, 1/1
//!
//! Flying, vigilance
//! When Momo leaves the battlefield, choose one —
//! • Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3
//! life.")
//! • Put a +1/+1 counter on target creature you control.
//! • Scry 2.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

static LAST_GIFT: Modal = Modal::choose(
    ModeCount::ONE,
    &[
        Mode::new(&create_tokens(you(), &FOOD, 1), &[]),
        Mode::new(
            &add_counters(target(), CounterKind::PlusOne, 1),
            &[TargetSpec::permanent(creature_you_control())],
        ),
        Mode::new(&scry(you(), 2), &[]),
    ],
);

pub static CARD: CardDef = Printed::MomoPlayfulPet
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::LEAVES).choosing(&LAST_GIFT)])
    .card()
    .creating(&[&FOOD]);
