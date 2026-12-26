// Generated from the card store by `just card header`: notes go below the end marker.
//! Bubbling Beebles {4}{U}
//! Creature — Beeble, 3/3
//!
//! This creature can't be blocked as long as defending player controls an enchantment.
// End of the generated card header.
// Provisional (unread ea54431b2c1f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BubblingBeebles
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })
    .only_if(&Condition::Compare(
        Amount::Count(&permanents_controlled_by(
            &Players::DefendingPlayer,
            Filter::Types(Types::ENCHANTMENT),
        )),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .card();
