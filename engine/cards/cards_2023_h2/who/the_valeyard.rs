// Generated from the card store by `just card header`: notes go below the end marker.
//! The Valeyard {2}{U}{B}{R}
//! Legendary Creature — Time Lord Noble, 4/5
//!
//! If an opponent would face a villainous choice, they face that choice an additional time. (They
//! can make the same or different choices.)
//! While voting, you may vote an additional time.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static VOTE_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MayVoteAgain,
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::TheValeyard
    .abilities(&[
        Ability::replacing(&Replacement::faces_villainous_choice_again(
            Players::EachOpponent,
        )),
        Ability::rule_change(&VOTE_AGAIN),
    ])
    .card();
