// Generated from the card store by `just card header`: notes go below the end marker.
//! Gourmand's Talent {G}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! During your turn, artifacts you control are Foods in addition to their other types and have
//! "{2}, {T}, Sacrifice this artifact: You gain 3 life."
//! {2}{G}: Level 2
//! Whenever you gain life for the first time each turn, create a 3/3 green Raccoon creature token.
//! {3}{G}: Level 3
//! Whenever you gain life for the first time each turn, put a +1/+1 counter on each creature you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gourmand's Talent
static RACCOON: CardDef = Token::RaccoonToken.card();

pub static CARD: CardDef = Printed::GourmandsTalent
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[
                Modification::AddSubtype(Subtype::Food),
                Modification::grant(0),
            ],
        }),
        Ability::level(2, Cost::mana(mana("{2}{G}"))),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE)
            .first_time_each_turn()
            .at_class_level(2)
            .effect(&create_tokens(you(), &RACCOON, 1)),
        Ability::level(3, Cost::mana(mana("{3}{G}"))),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE)
            .first_time_each_turn()
            .at_class_level(3)
            .effect(&add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            )),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card()
    .creating(&[&RACCOON]);
