// Generated from the card store by `just card header`: notes go below the end marker.
//! Neurok Spy {2}{U}
//! Creature — Human Rogue, 2/2
//!
//! This creature can't be blocked as long as defending player controls an artifact.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeurokSpy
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
