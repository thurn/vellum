// Generated from the card store by `just card header`: notes go below the end marker.
//! Child of the Pack {2}{R}{G}
//! Creature — Human Werewolf, 2/5
//!
//! {2}{R}{G}: Create a 2/2 green Wolf creature token.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Savage Packmate
//! Creature — Werewolf, 5/5
//!
//! Trample
//! Other creatures you control get +1/+0.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (unread 167784c424a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Child of the Pack // Savage Packmate
static WOLF: CardDef = Token::WolfTokenG.card();

pub static CARD: CardDef = card_with_shape(
    Card::ChildOfThePack,
    PrintedShape::ChildOfThePack,
    &[
        Printed::ChildOfThePack.abilities(&[
            Ability::activated(Cost::mana(mana("{2}{R}{G}"))).effect(&create_tokens(
                you(),
                &WOLF,
                1,
            )),
            Ability::daybound(),
        ]),
        Printed::SavagePackmate
            .keywords(Keywords::TRAMPLE)
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: Objects::Other(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]))),
                    condition: None,
                    modifications: &[Modification::ModifyPt(1, 0)],
                }),
                Ability::nightbound(),
            ]),
    ],
)
.creating(&[&WOLF]);
