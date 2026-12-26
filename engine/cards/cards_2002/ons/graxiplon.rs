// Generated from the card store by `just card header`: notes go below the end marker.
//! Graxiplon {5}{U}
//! Creature — Beast, 3/4
//!
//! This creature can't be blocked unless defending player controls three or more creatures that
//! share a creature type.
// End of the generated card header.
// Provisional (unread f52f9f7c2813, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Graxiplon
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::GreatestSharingCreatureType(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::DefendingPlayer),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(3),
    )))])
    .card();
