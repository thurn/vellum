// Generated from the card store by `just card header`: notes go below the end marker.
//! The Legend of Kyoshi {4}{G}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Draw cards equal to the greatest power among creatures you control.
//! II — Earthbend X, where X is the number of cards in your hand. That land becomes an Island in
//! addition to its other types.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Avatar Kyoshi
//! Legendary Creature — Avatar, 5/4
//!
//! Lands you control have trample and hexproof.
//! {T}: Add X mana of any one color, where X is the greatest power among creatures you control.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const GREATEST_POWER: Amount = Amount::Greatest(Stat::Power, &permanents(creature_you_control()));

pub static CARD: CardDef = card_with_shape(
    Card::TheLegendOfKyoshi,
    PrintedShape::TheLegendOfKyoshi,
    &[
        Printed::TheLegendOfKyoshi.abilities(&[
            Ability::chapter(1).effect(&Effect::Draw {
                player: you(),
                count: GREATEST_POWER,
            }),
            Ability::chapter(2)
                .target(&earthbend_target())
                .effect(&sequence(&[
                    earthbend(target(), Amount::Count(&hand_of(&Players::You))),
                    modify(
                        target(),
                        &[Modification::AddSubtype(Subtype::Island)],
                        Duration::Indefinite,
                    ),
                ])),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::AvatarKyoshi.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[Filter::Types(Types::LAND), yours()])),
                condition: None,
                modifications: &[Modification::AddKeywords(
                    Keywords::TRAMPLE.union(Keywords::HEXPROOF),
                )],
            }),
            Ability::mana_of(Cost::TAP, &[Term::counted_of_one_color(GREATEST_POWER)]),
        ]),
    ],
);
