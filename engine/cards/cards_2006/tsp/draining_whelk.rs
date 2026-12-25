// Generated from the card store by `just card header`: notes go below the end marker.
//! Draining Whelk {4}{U}{U}
//! Creature — Illusion, 1/1
//!
//! Flash
//! Flying
//! When this creature enters, counter target spell. Put X +1/+1 counters on this creature, where X
//! is that spell's mana value.
// End of the generated card header.
// Provisional (unread ff9dc031436a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrainingWhelk
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::ManaValue(target()),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::That(ReferenceNoun::Spell)),
    ])])
    .card();
