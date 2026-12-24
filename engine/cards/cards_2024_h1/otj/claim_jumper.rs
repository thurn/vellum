// Generated from the card store by `just card header`: notes go below the end marker.
//! Claim Jumper {2}{W}
//! Creature — Rabbit Mercenary, 3/3
//!
//! Vigilance
//! When this creature enters, if an opponent controls more lands than you, you may search your
//! library for a Plains card and put it onto the battlefield tapped. Then if an opponent controls
//! more lands than you, repeat this process once. If you search your library this way, shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));

const AN_OPPONENT_HAS_MORE_LANDS: Condition = Condition::Compare(
    Amount::Most(each_opponent(), &YOUR_LANDS),
    Comparison::MoreThan,
    YOUR_LANDS,
);

const SEARCH: Effect = search(
    you(),
    Filter::Subtype(Subtype::Plains),
    Found::OntoBattlefieldTappedWithoutShuffle,
);

pub static CARD: CardDef = Printed::ClaimJumper
    .keywords(Keywords::VIGILANCE)
    // The second search is inside the first offer: declining the first and taking the second would
    // be searching once. The library is shuffled once, after the last search.
    .abilities(&[when_enters(&may(
        you(),
        &sequence(&[
            SEARCH,
            if_then(AN_OPPONENT_HAS_MORE_LANDS, &may(you(), &SEARCH)),
            Effect::Shuffle { player: you() },
        ]),
    ))
    .only_if(&AN_OPPONENT_HAS_MORE_LANDS)])
    .card();
