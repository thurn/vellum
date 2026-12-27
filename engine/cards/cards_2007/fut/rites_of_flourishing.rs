// Generated from the card store by `just card header`: notes go below the end marker.
//! Rites of Flourishing {2}{G}
//! Enchantment
//!
//! At the beginning of each player's draw step, that player draws an additional card.
//! Each player may play an additional land on each of their turns.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RitesOfFlourishing
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachPlayer))
            .effect(&draw(that_player(), 1)),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
