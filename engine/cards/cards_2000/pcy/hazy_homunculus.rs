// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazy Homunculus {1}{U}
//! Creature — Homunculus Illusion, 1/1
//!
//! This creature can't be blocked as long as defending player controls an untapped land.
// End of the generated card header.
// Provisional (unread 66b0a8538499, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HazyHomunculus
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })
    .only_if(&Condition::Compare(
        Amount::Count(&permanents_controlled_by(
            &Players::DefendingPlayer,
            Filter::All(&[Filter::Types(Types::LAND), Filter::Not(&Filter::Tapped)]),
        )),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .card();
