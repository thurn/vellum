// Generated from the card store by `just card header`: notes go below the end marker.
//! Ethereal Whiskergill {3}{U}
//! Creature — Elemental, 4/3
//!
//! Flying
//! This creature can't attack unless defending player controls an Island.
// End of the generated card header.
// Provisional (unread e0b85683ab0e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtherealWhiskergill
    .keywords(Keywords::FLYING)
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
