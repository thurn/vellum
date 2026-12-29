// Generated from the card store by `just card header`: notes go below the end marker.
//! Will the Wise {W}{B}
//! Legendary Creature — Human, 1/2
//!
//! When Will the Wise enters or leaves the battlefield, each opponent may investigate. Each
//! opponent who doesn't loses 1 life. You investigate X times, where X is one plus the number of
//! opponents who investigated this way.
//! Friends forever (You can have two commanders if both have friends forever.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate_times};

const INVESTIGATED: Players = Players::WithNumber(NumberRank::Chose(0));
const DECLINED: Players = Players::WithNumber(NumberRank::Chose(1));

static THEY_INVESTIGATE: KeywordEffect = KeywordEffect::Investigate {
    player: that_player(),
    count: 1,
    token: &CLUE,
};

/// "X times, where X is one plus the number of opponents who investigated this way": it counts the
/// players who did, however many Clues each of them created.
static YOU_INVESTIGATE: KeywordEffect =
    investigate_times(&Amount::Plus(1, &Amount::PlayerCount(INVESTIGATED)));

static OFFER: Effect = sequence(&[
    Effect::collect_options(
        each_opponent(),
        each_opponent(),
        &["investigate"],
        &[
            for_each_player(INVESTIGATED, &Effect::Keyword(&THEY_INVESTIGATE)),
            lose_life(DECLINED, 1),
        ],
    ),
    Effect::Keyword(&YOU_INVESTIGATE),
]);

pub static CARD: CardDef = Printed::WillTheWise
    .abilities(&[
        when_enters(&OFFER),
        when_leaves(&OFFER).in_paragraph_before(),
        Ability::commander_keyword(CommanderKeyword::FriendsForever),
    ])
    .wordings(&[Wording::of(0).says_you(), Wording::of(1).says_you()])
    .card()
    .creating(&[&CLUE]);
