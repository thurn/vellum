// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulvenwald Oddity {2}{G}{G}
//! Creature — Beast, 4/4
//!
//! Trample, haste
//! {5}{G}{G}: Transform this creature.
//!
//! Ulvenwald Behemoth
//! Creature — Beast Horror, 8/8
//!
//! Trample, haste
//! Other creatures you control get +1/+1 and have trample and haste.
// End of the generated card header.
// Provisional (unread 5e3ea4a6f74c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::UlvenwaldOddity,
    PrintedShape::UlvenwaldOddity,
    &[
        Printed::UlvenwaldOddity
            .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
            .abilities(&[
                Ability::activated(Cost::mana(mana("{5}{G}{G}"))).effect(&transform(this()))
            ]),
        Printed::UlvenwaldBehemoth
            .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                condition: None,
                modifications: &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
                ],
            })]),
    ],
);
