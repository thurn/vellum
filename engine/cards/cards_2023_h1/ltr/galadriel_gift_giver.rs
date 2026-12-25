// Generated from the card store by `just card header`: notes go below the end marker.
//! Galadriel, Gift-Giver {3}{G}{G}
//! Legendary Creature — Elf Noble, 4/4
//!
//! Whenever Galadriel enters or attacks, choose one —
//! • Put a +1/+1 counter on another target creature.
//! • Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3
//! life.")
//! • Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of
//! any color.")
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{FOOD, TREASURE};

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

static GIFTS: Modal = Modal::choose_one(&[
    Mode::new(
        &add_counters(target(), CounterKind::PlusOne, 1),
        &[TargetSpec::creature().other()],
    ),
    Mode::new(&create_tokens(you(), &FOOD, 1), &[]),
    Mode::new(&create_tokens(you(), &TREASURE, 1), &[]),
]);

pub static CARD: CardDef = Printed::GaladrielGiftGiver
    .abilities(&[Ability::triggered(&ENTERS_OR_ATTACKS).choosing(&GIFTS)])
    .card()
    .creating(&[&FOOD, &TREASURE]);
