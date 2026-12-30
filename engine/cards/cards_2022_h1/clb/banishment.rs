// Generated from the card store by `just card header`: notes go below the end marker.
//! Banishment {3}{W}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, exile target nonland permanent an opponent controls and all other
//! nonland permanents your opponents control with the same name as that permanent until this
//! enchantment leaves the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT: Objects = target();
const NAMESAKES: Objects = Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &Players::EachOpponent,
    filter: Filter::All(&[nonland(), Filter::SameNameAs(&THAT)]),
};

pub static CARD: CardDef = Printed::Banishment
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&exile_until_this_leaves(Objects::And(&THAT, &NAMESAKES))).target(
            &TargetSpec::permanent(Filter::All(&[
                nonland(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ),
    ])
    .card();
