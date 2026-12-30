// Generated from the card store by `just card header`: notes go below the end marker.
//! Boreas Charger {2}{W}
//! Creature — Pegasus, 2/1
//!
//! Flying
//! When this creature leaves the battlefield, choose an opponent who controls more lands than you.
//! Search your library for a number of Plains cards equal to the difference, reveal those cards,
//! put one of them onto the battlefield tapped and the rest into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LANDS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
]));

static THEIR_LANDS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::Chosen),
]));

/// "Search your library for a number of Plains cards equal to the difference, reveal those
/// cards, put one of them onto the battlefield tapped and the rest into your hand, then shuffle."
static SEARCH: Effect = Effect::Search {
    player: Players::You,
    filter: Filter::Subtype(Subtype::Plains),
    count: Amount::Difference(&Amount::Count(&THEIR_LANDS), &Amount::Count(&LANDS)),
    found: Found::Split {
        first: PutTo::Battlefield { tapped: true },
        rest: PutTo::Hand { reveal: true },
    },
};

pub static CARD: CardDef = Printed::BoreasCharger
    .keywords(Keywords::FLYING)
    .abilities(&[when_leaves(&Effect::Choice(ChoiceEffect::WithOpponent {
        eligible: Players::OpponentsControllingMore(Types::LAND),
        then: &SEARCH,
    }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOREAS: &str = Card::BoreasCharger;
    const UNSUMMON: &str = Card::Unsummon;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "With an opponent no further ahead in lands, leaving searches for nothing",
    )
    .interaction(&[UNSUMMON])
    .battlefield(P0, &[BOREAS, Card::Island])
    .battlefield(P1, &[Card::Forest])
    .hand(P0, &[UNSUMMON])
    .library(P0, &[Card::Plains])
    .actions(&[
        ME.casts(UNSUMMON),
        Resolve,
        Resolve,
        ME.has(Zone::Hand, BOREAS, 1),
        ME.has(Zone::Library, Card::Plains, 1),
        ME.controls(Card::Plains, 0),
    ])];
}
