// Generated from the card store by `just card header`: notes go below the end marker.
//! Study the Classics {2}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature, then double the number of +1/+1 counters on it. You gain
//! life equal to the number of +1/+1 counters on that creature.
// End of the generated card header.
// Provisional (unread 86370b498e61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StudyTheClassics
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            double_counters(target(), CounterKind::PlusOne),
            Effect::GainLife {
                player: you(),
                amount: Amount::Counters(nth_target(0), CounterKind::PlusOne),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop]).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();
