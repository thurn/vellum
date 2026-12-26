// Generated from the card store by `just card header`: notes go below the end marker.
//! Bouncing Beebles {2}{U}
//! Creature — Beeble, 2/2
//!
//! This creature can't be blocked as long as defending player controls an artifact.
// End of the generated card header.
// Provisional (unread 7054c7ebe5a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BouncingBeebles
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
