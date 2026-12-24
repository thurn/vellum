// Generated from the card store by `just card header`: notes go below the end marker.
//! Temur Ascendancy {G}{U}{R}
//! Enchantment
//!
//! Creatures you control have haste.
//! Whenever a creature you control with power 4 or greater enters, you may draw a card.
// End of the generated card header.
// Provisional (unread 84e8c32a87ae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(4),
    ])),
);

pub static CARD: CardDef = Printed::TemurAscendancy
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
