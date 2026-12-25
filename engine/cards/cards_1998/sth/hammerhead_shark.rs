// Generated from the card store by `just card header`: notes go below the end marker.
//! Hammerhead Shark {1}{U}
//! Creature — Shark, 2/3
//!
//! This creature can't attack unless defending player controls an Island.
// End of the generated card header.
// Provisional (unread a411128312af, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HammerheadShark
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
