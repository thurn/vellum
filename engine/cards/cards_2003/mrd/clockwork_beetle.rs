// Generated from the card store by `just card header`: notes go below the end marker.
//! Clockwork Beetle {1}
//! Artifact Creature — Insect, 0/0
//!
//! This creature enters with two +1/+1 counters on it.
//! Whenever this creature attacks or blocks, remove a +1/+1 counter from it at end of combat.
// End of the generated card header.
// Provisional (unread 427878f08e23, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = delay(3);

pub static CARD: CardDef = Printed::ClockworkBeetle
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&remove_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
