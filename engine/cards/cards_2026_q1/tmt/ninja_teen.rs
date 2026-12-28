// Generated from the card store by `just card header`: notes go below the end marker.
//! Ninja Teen {2}{B}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! Whenever a creature you control leaves the battlefield, each opponent loses 1 life.
//! {1}{B}: Level 2
//! Creatures you control get +1/+0 and have menace.
//! {B}: Level 3
//! Creature cards in your graveyard have sneak {3}{B}.
//! You may cast creature spells from your graveyard using their sneak abilities.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_LEAVES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Leaves,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

static SNEAK_FROM_GRAVEYARD: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::GraveyardKeyed {
        cards: Filter::Types(Types::CREATURE),
        keyword: CostKeyword::Sneak,
        cost: mana("{3}{B}"),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::NinjaTeen
    .abilities(&[
        Ability::triggered(&CREATURE_LEAVES).effect(&lose_life(each_opponent(), 1)),
        Ability::level(2, Cost::mana(mana("{1}{B}"))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        })
        .at_class_level(2),
        Ability::level(3, Cost::mana(mana("{B}"))),
        Ability::rule_change(&SNEAK_FROM_GRAVEYARD).at_class_level(3),
    ])
    .card();
