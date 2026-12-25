// Generated from the card store by `just card header`: notes go below the end marker.
//! King T'Challa {1}{W}{U}
//! Legendary Creature — Human Noble Hero, 3/2
//!
//! Flash
//! Whenever a player draws their second card each turn, you draw a card.
//! {4}{W}{U}: Transform King T'Challa. Activate only as a sorcery.
//!
//! Black Panther, Hope Enduring {4}{W}{U}
//! Legendary Creature — Human Warrior Hero, 3/3
//!
//! Flash
//! Double strike
//! Prevent all damage that would be dealt to Black Panther.
//! Whenever Black Panther deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread ad13844ea866, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = card_with_shape(
    Card::KingTchalla,
    PrintedShape::KingTchalla,
    &[
        Printed::KingTchalla
            .keywords(Keywords::FLASH)
            .abilities(&[
                Ability::triggered(&const { Trigger::draws_nth(each_player(), 2) })
                    .effect(&draw(you(), 1)),
                Ability::activated(Cost::mana(mana("{4}{W}{U}")))
                    .as_a_sorcery()
                    .effect(&transform(this())),
            ])
            .wordings(&[Wording::of(0).says_you()]),
        Printed::BlackPantherHopeEnduring
            .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::FLASH))
            .abilities(&[
                Ability::replacing(&Replacement {
                    replaces: Replaced::Damage(&DamageMatch {
                        source: Filter::Any,
                        to: Some(Recipients::Permanents(Objects::This)),
                        combat: None,
                    }),
                    rewrite: Rewrite::PreventAll,
                }),
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                    .effect(&draw(you(), 1)),
            ]),
    ],
);
