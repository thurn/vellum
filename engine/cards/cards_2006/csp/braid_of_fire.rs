// Generated from the card store by `just card header`: notes go below the end marker.
//! Braid of Fire {1}{R}
//! Enchantment
//!
//! Cumulative upkeep—Add {R}. (At the beginning of your upkeep, put an age counter on this
//! permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ADD_RED: Effect = add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1));
static UPKEEP: Effect = Effect::Keyword(&KeywordEffect::CumulativeUpkeepAction(&UpkeepAction {
    each: &ADD_RED,
    limit: UpkeepLimit::None,
}));

pub static CARD: CardDef = Printed::BraidOfFire
    .abilities(&[Ability::cumulative_upkeep_action(&UPKEEP)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
