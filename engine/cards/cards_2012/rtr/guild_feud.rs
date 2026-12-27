// Generated from the card store by `just card header`: notes go below the end marker.
//! Guild Feud {5}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, target opponent reveals the top three cards of their library,
//! may put a creature card from among them onto the battlefield, then puts the rest into their
//! graveyard. You do the same with the top three cards of your library. If two creatures are put
//! onto the battlefield this way, those creatures fight each other.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DIG_AND_FIGHT: KeywordEffect = KeywordEffect::DigBothAndFight {
    opponent: target_player(),
    look: 3,
    filter: creature(),
};

pub static CARD: CardDef = Printed::GuildFeud
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&Effect::Keyword(&DIG_AND_FIGHT)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
