// Generated from the card store by `just card header`: notes go below the end marker.
//! Ballot Broker {2}{W}
//! Creature — Human Advisor, 2/3
//!
//! While voting, you may vote an additional time. (The votes can be for different choices or for
//! the same choice.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static VOTE_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MayVoteAgain,
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::BallotBroker
    .abilities(&[Ability::rule_change(&VOTE_AGAIN)])
    .card();
