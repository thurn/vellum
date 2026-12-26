// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonepicker Skirge {2}{B}
//! Creature — Phyrexian Imp, 2/2
//!
//! Flying
//! Corrupted — As long as an opponent has three or more poison counters, this creature has
//! deathtouch and lifelink.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An opponent has three or more poison counters."
const CORRUPTED: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::PlayerCounters(Players::You, CounterKind::Poison),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::BonepickerSkirge
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(CORRUPTED),
        modifications: &[Modification::AddKeywords(
            Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
        )],
    })
    .corrupted()])
    .card();
