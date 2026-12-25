// Generated from the card store by `just card header`: notes go below the end marker.
//! Aetherblade Agent {1}{B}
//! Creature — Human Rogue, 1/1
//!
//! Deathtouch
//! {4}{U/P}: Transform this creature. Activate only as a sorcery. ({U/P} can be paid with either
//! {U} or 2 life.)
//!
//! Gitaxian Mindstinger
//! Creature — Phyrexian Rogue, 3/3
//!
//! Deathtouch
//! Whenever this creature deals combat damage to a player or battle, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AetherbladeAgent,
    PrintedShape::AetherbladeAgent,
    &[
        Printed::AetherbladeAgent
            .keywords(Keywords::DEATHTOUCH)
            .abilities(&[Ability::activated(Cost::mana(mana("{4}{U/P}")))
                .as_a_sorcery()
                .effect(&transform(this()))]),
        Printed::GitaxianMindstinger
            .keywords(Keywords::DEATHTOUCH)
            .abilities(&[
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_BATTLE)
                    .effect(&draw(you(), 1)),
            ]),
    ],
);
