// Generated from the card store by `just card header`: notes go below the end marker.
//! Underworld Coinsmith {W}{B}
//! Enchantment Creature — Human Cleric, 2/2
//!
//! Constellation — Whenever this creature or another enchantment you control enters, you gain 1
//! life.
//! {W}{B}, Pay 1 life: Each opponent loses 1 life.
// End of the generated card header.
// Provisional (unread ba00f98f0b4c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::UnderworldCoinsmith
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of(mana("{W}{B}"), &[CostPart::Life(1)]))
            .effect(&lose_life(each_opponent(), 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
