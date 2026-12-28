// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Lavarunner {3}{R}
//! Creature — Goblin Warrior, 1/1
//!
//! Haste
//! Whenever this creature deals damage to an opponent, flip it.
//!
//! Tok-Tok, Volcano Born
//! Legendary Creature — Goblin Shaman, 2/2
//!
//! Protection from red
//! If a red source would deal damage to a player, it deals that much damage plus 1 to that player
//! instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AkkiLavarunner,
    PrintedShape::AkkiLavarunner,
    &[
        Printed::AkkiLavarunner
            .keywords(Keywords::HASTE)
            .abilities(&[
                Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT).effect(&flip(this()))
            ]),
        Printed::TokTokVolcanoBorn.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: this(),
                condition: None,
                modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
            }),
            Ability::replacing(&damage_plus(
                &DamageMatch {
                    source: Filter::Colors(Colors::RED),
                    to: Some(Recipients::Players(each_player())),
                    combat: None,
                },
                1,
            )),
        ]),
    ],
);
