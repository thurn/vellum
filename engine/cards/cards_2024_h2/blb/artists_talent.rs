// Generated from the card store by `just card header`: notes go below the end marker.
//! Artist's Talent {1}{R}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! Whenever you cast a noncreature spell, you may discard a card. If you do, draw a card.
//! {2}{R}: Level 2
//! Noncreature spells you cast cost {1} less to cast.
//! {2}{R}: Level 3
//! If a source you control would deal noncombat damage to an opponent or a permanent an opponent
//! controls, it deals that much damage plus 2 instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtistsTalent
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
        Ability::level(2, Cost::mana(mana("{2}{R}"))),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            noncreature(),
            SpellCost::Less(1),
        ))
        .at_class_level(2),
        Ability::level(3, Cost::mana(mana("{2}{R}"))),
        Ability::replacing(&damage_plus(
            &DamageMatch {
                source: yours(),
                to: Some(Recipients::Both(
                    Players::EachOpponent,
                    permanents(Filter::Whose(&Players::EachOpponent)),
                )),
                combat: Some(false),
            },
            2,
        ))
        .at_class_level(3),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
