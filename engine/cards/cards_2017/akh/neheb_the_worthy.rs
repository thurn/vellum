// Generated from the card store by `just card header`: notes go below the end marker.
//! Neheb, the Worthy {1}{B}{R}
//! Legendary Creature — Minotaur Warrior, 2/2
//!
//! First strike
//! Other Minotaurs you control have first strike.
//! As long as you have one or fewer cards in hand, Minotaurs you control get +2/+0.
//! Whenever Neheb deals combat damage to a player, each player discards a card.
// End of the generated card header.
// Provisional (unread 4e5e1efe2795, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NehebTheWorthy
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Minotaur),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Minotaur),
            ])),
            condition: Some(Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::AtMost,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&discard(each_player(), 1)),
    ])
    .card();
