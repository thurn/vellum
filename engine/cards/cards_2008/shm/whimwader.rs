// Generated from the card store by `just card header`: notes go below the end marker.
//! Whimwader {4}{U}
//! Creature — Elemental, 6/4
//!
//! This creature can't attack unless defending player controls a blue permanent.
// End of the generated card header.
// Provisional (unread 7a7f811b825c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Whimwader
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&permanents_controlled_by(
            &Players::DefendingPlayer,
            Filter::Colors(Colors::BLUE),
        )),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();
