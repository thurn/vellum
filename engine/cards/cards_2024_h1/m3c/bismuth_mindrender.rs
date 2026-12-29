// Generated from the card store by `just card header`: notes go below the end marker.
//! Bismuth Mindrender {3}{B}
//! Creature — Eldrazi, 4/3
//!
//! Devoid (This card has no color.)
//! Menace
//! Whenever this creature deals combat damage to a player, that player exiles cards from the top of
//! their library until they exile a nonland card. You may cast that card by paying life equal to
//! the spell's mana value rather than paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAST: Effect = may_cast_on(
    Players::You,
    those(),
    &CastTerms::PLAIN.pay_life_mana_value(),
);

pub static CARD: CardDef = Printed::BismuthMindrender
    .keywords(Keywords::DEVOID.union(Keywords::MENACE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::ExileUntil {
            player: Players::ThatPlayer,
            matching: ExileMatch::Card {
                filter: nonland(),
                below: None,
            },
            when_found: &CAST,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
