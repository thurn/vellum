// Generated from the card store by `just card header`: notes go below the end marker.
//! Vebulid {B}
//! Creature — Phyrexian Horror, 0/0
//!
//! This creature enters with a +1/+1 counter on it.
//! At the beginning of your upkeep, you may put a +1/+1 counter on this creature.
//! When this creature attacks or blocks, destroy it at end of combat.
// End of the generated card header.
// Provisional (unread 76e0bc1eea3f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = delay(4);

pub static CARD: CardDef = Printed::Vebulid
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1))),
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(this())),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .card();
