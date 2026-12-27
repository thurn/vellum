// Generated from the card store by `just card header`: notes go below the end marker.
//! Chained Throatseeker {5}{U}
//! Creature — Phyrexian Horror, 5/5
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! This creature can't attack unless defending player is poisoned.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainedThroatseeker
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::PlayerCounters(Players::DefendingPlayer, CounterKind::Poison),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();
