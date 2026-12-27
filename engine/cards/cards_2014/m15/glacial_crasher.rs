// Generated from the card store by `just card header`: notes go below the end marker.
//! Glacial Crasher {4}{U}{U}
//! Creature — Elemental, 5/5
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! This creature can't attack unless there is a Mountain on the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlacialCrasher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&permanents(Filter::Subtype(Subtype::Mountain))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();
