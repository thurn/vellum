// Generated from the card store by `just card header`: notes go below the end marker.
//! Varchild's War-Riders {1}{R}
//! Creature — Human Warrior, 3/4
//!
//! Cumulative upkeep—Have an opponent create a 1/1 red Survivor creature token. (At the beginning
//! of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its
//! upkeep cost for each age counter on it.)
//! Trample; rampage 1 (Whenever this creature becomes blocked, it gets +1/+1 until end of turn for
//! each creature blocking it beyond the first.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Varchild's War-Riders

static SURVIVOR: CardDef = Token::SurvivorToken.card();

static SURVIVE: Effect = sequence(&[
    choose_value(you(), ChosenKind::Opponent),
    create_tokens(Players::Chosen, &SURVIVOR, 1),
]);
static UPKEEP: Effect = Effect::Keyword(&KeywordEffect::CumulativeUpkeepAction(&UpkeepAction {
    each: &SURVIVE,
    limit: UpkeepLimit::None,
}));

pub static CARD: CardDef = Printed::VarchildsWarRiders
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::cumulative_upkeep_action(&UPKEEP),
        Ability::rampage(1),
    ])
    .card()
    .creating(&[&SURVIVOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
