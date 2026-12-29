// Generated from the card store by `just card header`: notes go below the end marker.
//! Boss Uramon, Shadow's Reach {3}{B}
//! Legendary Creature — Human Rogue, 2/2
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Attacking Ninjas and Rogues you control have deathtouch.
//! Whenever one or more Ninjas and/or Rogues you control deal combat damage to a player, create a
//! 1/1 black Rat Rogue creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Boss Uramon, Shadow's Reach
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Ninja),
            Filter::Subtype(Subtype::Rogue),
        ]),
        Filter::Whose(&Players::You),
    ]),
    Players::EachPlayer,
);
static RAT_ROGUE: CardDef = Token::RatRogueToken.card();

pub static CARD: CardDef = Printed::BossUramonShadowsReach
    .keywords(Keywords::SHADOW)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Ninja),
                    Filter::Subtype(Subtype::Rogue),
                ]),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &RAT_ROGUE, 1)),
    ])
    .card()
    .creating(&[&RAT_ROGUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
