// Generated from the card store by `just card header`: notes go below the end marker.
//! Verge Rangers {2}{W}
//! Creature — Human Scout Ranger, 3/3
//!
//! First strike
//! You may look at the top card of your library any time.
//! As long as an opponent controls more lands than you, you may play lands from the top of your
//! library. (You can play a land this way only if you have an available land play remaining.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));

pub static CARD: CardDef = Printed::VergeRangers
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Library),
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::Most(each_opponent(), &YOUR_LANDS),
            Comparison::MoreThan,
            YOUR_LANDS,
        )),
    ])
    .card();
