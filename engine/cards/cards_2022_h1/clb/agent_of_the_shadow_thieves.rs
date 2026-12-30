// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent of the Shadow Thieves {1}{B}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "Whenever this creature attacks a player, if no opponent has
//! more life than that player, put a +1/+1 counter on this creature. It gains deathtouch and
//! indestructible until end of turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgentOfTheShadowThieves
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::triggered(&Trigger::ATTACKS.attacking(Players::EachOpponent))
            .only_if(&Condition::DefenderAtMaxOpponentLife)
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                modify(
                    this(),
                    &[Modification::AddKeywords(
                        Keywords::DEATHTOUCH.union(Keywords::INDESTRUCTIBLE),
                    )],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
