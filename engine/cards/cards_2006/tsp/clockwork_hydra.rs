// Generated from the card store by `just card header`: notes go below the end marker.
//! Clockwork Hydra {5}
//! Artifact Creature — Hydra, 0/0
//!
//! This creature enters with four +1/+1 counters on it.
//! Whenever this creature attacks or blocks, remove a +1/+1 counter from it. If you do, it deals 1
//! damage to any target.
//! {T}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread ff7a88f7fa09, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = sequence(&[
    remove_counters(this(), CounterKind::PlusOne, 1),
    if_then(Condition::Did, &deal_damage_to_any_target(1)),
]);

pub static CARD: CardDef = Printed::ClockworkHydra
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(4),
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::any_target())
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .target(&TargetSpec::any_target())
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .card();
