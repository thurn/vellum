// Generated from the card store by `just card header`: notes go below the end marker.
//! Progenitor Exarch {X}{X}{W}
//! Creature — Phyrexian Cat Cleric, 1/2
//!
//! When this creature enters, incubate 3 X times. (To incubate 3, create an Incubator token with
//! three +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian
//! artifact creature.)
//! {T}: Transform target Incubator token you control.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProgenitorExarch
    .abilities(&[
        when_enters(&do_times(
            &Amount::X,
            &Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(3))),
        )),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Token,
                Filter::Subtype(Subtype::Incubator),
                Filter::Whose(&Players::You),
            ])))
            .effect(&transform(target())),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
