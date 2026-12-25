// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Vatkeeper {1}{B}{G}
//! Creature — Phyrexian Elf, 3/3
//!
//! When this creature enters, incubate 2. (Create an Incubator token with two +1/+1 counters on it
//! and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
//! {5}: Transform target Incubator token you control. Double the number of +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const INCUBATOR_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Token,
    Filter::Subtype(Subtype::Incubator),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::ElvishVatkeeper
    .abilities(&[
        when_enters(&Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(2)))),
        Ability::activated(Cost::mana(mana("{5}")))
            .target(&TargetSpec::permanent(INCUBATOR_YOU_CONTROL))
            .effect(&sequence(&[
                transform(target()),
                double_counters(target(), CounterKind::PlusOne),
            ])),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
