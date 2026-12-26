// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrapdiver Serpent {5}{U}{U}
//! Creature — Serpent, 5/5
//!
//! This creature can't be blocked as long as defending player controls an artifact.
// End of the generated card header.
// Provisional (unread 6067475740a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrapdiverSerpent
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })
    .only_if(&Condition::Compare(
        Amount::Count(&permanents_controlled_by(
            &Players::DefendingPlayer,
            Filter::Types(Types::ARTIFACT),
        )),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .card();
