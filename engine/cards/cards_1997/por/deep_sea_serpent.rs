// Generated from the card store by `just card header`: notes go below the end marker.
//! Deep-Sea Serpent {4}{U}{U}
//! Creature — Serpent, 5/5
//!
//! This creature can't attack unless defending player controls an Island.
// End of the generated card header.
// Provisional (unread 15115d8a432b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepSeaSerpent
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&permanents_controlled_by(
            &Players::DefendingPlayer,
            Filter::Subtype(Subtype::Island),
        )),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();
