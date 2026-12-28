// Generated from the card store by `just card header`: notes go below the end marker.
//! Sheltering Ancient {1}{G}
//! Creature — Treefolk, 5/5
//!
//! Trample
//! Cumulative upkeep—Put a +1/+1 counter on a creature an opponent controls. (At the beginning of
//! your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep
//! cost for each age counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OPPONENTS_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]));
static PUT_COUNTER: Effect = sequence(&[
    choose(
        you(),
        OPPONENTS_CREATURES,
        Prompt::new(Purpose::Choose).most(1),
    ),
    add_counters(those(), CounterKind::PlusOne, 1),
]);
static UPKEEP: Effect = Effect::Keyword(&KeywordEffect::CumulativeUpkeepAction(&UpkeepAction {
    each: &PUT_COUNTER,
    limit: UpkeepLimit::AnyOf(OPPONENTS_CREATURES),
}));

pub static CARD: CardDef = Printed::ShelteringAncient
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::cumulative_upkeep_action(&UPKEEP)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
