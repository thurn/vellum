// Generated from the card store by `just card header`: notes go below the end marker.
//! Treebeard, Gracious Host {2}{G}{W}
//! Legendary Creature — Treefolk, 0/5
//!
//! Trample, ward {2}
//! When Treebeard enters, create two Food tokens.
//! Whenever you gain life, put that many +1/+1 counters on target Halfling or Treefolk.
// End of the generated card header.
// Provisional (unread 40a997f6b1a3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::TreebeardGraciousHost
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        when_enters(&create_tokens(you(), &FOOD, 2)),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Halfling),
                    Filter::Subtype(Subtype::Treefolk),
                ]),
            ))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            }),
    ])
    .card()
    .creating(&[&FOOD]);
