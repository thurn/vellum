// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Shards {1}{W}
//! Snow Creature — Wall, 1/8
//!
//! Defender, flying
//! Cumulative upkeep—An opponent gains 1 life. (At the beginning of your upkeep, put an age counter
//! on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GAIN: Effect = sequence(&[
    choose_value(you(), ChosenKind::Opponent),
    gain_life(Players::Chosen, 1),
]);
static UPKEEP: Effect = Effect::Keyword(&KeywordEffect::CumulativeUpkeepAction(&UpkeepAction {
    each: &GAIN,
    limit: UpkeepLimit::None,
}));

pub static CARD: CardDef = Printed::WallOfShards
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[Ability::cumulative_upkeep_action(&UPKEEP)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
