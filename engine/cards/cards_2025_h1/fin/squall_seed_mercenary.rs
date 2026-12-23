// Generated from the card store by `just card header`: notes go below the end marker.
//! Squall, SeeD Mercenary {2}{W}{B}
//! Legendary Creature — Human Knight Mercenary, 3/4
//!
//! Rough Divide — Whenever a creature you control attacks alone, it gains double strike until end
//! of turn.
//! Whenever Squall deals combat damage to a player, return target permanent card with mana value 3
//! or less from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

#![allow(clippy::doc_markdown, reason = "SeeD is a word of the card's name")]

use crate::prelude::*;

pub static CARD: CardDef = Printed::SquallSeedMercenary
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::attacks_alone(
                    vellum_card::Subject::A(creature_you_control()),
                    Players::You,
                )
            },
        )
        .effect(&modify(
            Objects::TriggeredOn,
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::PERMANENT),
                mana_value_at_most(3),
                yours(),
            ])))
            .effect(&return_to_battlefield(target())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Rough Divide")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
