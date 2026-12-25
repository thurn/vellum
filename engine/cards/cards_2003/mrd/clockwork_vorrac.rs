// Generated from the card store by `just card header`: notes go below the end marker.
//! Clockwork Vorrac {5}
//! Artifact Creature — Boar Beast, 0/0
//!
//! Trample
//! This creature enters with four +1/+1 counters on it.
//! Whenever this creature attacks or blocks, remove a +1/+1 counter from it at end of combat.
//! {T}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread add1475c476c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = delay(4);

pub static CARD: CardDef = Printed::ClockworkVorrac
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(4),
        )),
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&remove_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
