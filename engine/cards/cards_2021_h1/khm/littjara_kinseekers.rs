// Generated from the card store by `just card header`: notes go below the end marker.
//! Littjara Kinseekers {3}{U}
//! Creature — Shapeshifter, 2/4
//!
//! Changeling (This card is every creature type.)
//! When this creature enters, if you control three or more creatures that share a creature type,
//! put a +1/+1 counter on this creature, then scry 1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LittjaraKinseekers
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::GreatestSharingCreatureType(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            scry(you(), 1),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::Name)])])
    .card();
