// Generated from the card store by `just card header`: notes go below the end marker.
//! Jötun Grunt {1}{W}
//! Creature — Giant Soldier, 4/4
//!
//! Cumulative upkeep—Put two cards from a single graveyard on the bottom of their owner's library.
//! (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless
//! you pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ALL_GRAVEYARDS: Objects = Objects::InZoneOf {
    zone: Zone::Graveyard,
    players: &Players::EachPlayer,
    filter: Filter::Any,
};
static BOTTOM_TWO: Effect = sequence(&[
    choose_cards_among(you(), ALL_GRAVEYARDS, 2),
    put_into_library(those(), LibraryPosition::BottomAnyOrder),
]);
static UPKEEP: Effect = Effect::Keyword(&KeywordEffect::CumulativeUpkeepAction(&UpkeepAction {
    each: &BOTTOM_TWO,
    limit: UpkeepLimit::CardsOfOneGraveyard(2),
}));

pub static CARD: CardDef = Printed::JotunGrunt
    .abilities(&[Ability::cumulative_upkeep_action(&UPKEEP)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
