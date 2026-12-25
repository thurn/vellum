// Generated from the card store by `just card header`: notes go below the end marker.
//! Ayara, First of Locthwain {B}{B}{B}
//! Legendary Creature — Elf Noble, 2/3
//!
//! Whenever Ayara or another black creature you control enters, each opponent loses 1 life and you
//! gain 1 life.
//! {T}, Sacrifice another black creature: Draw a card.
// End of the generated card header.
// Provisional (unread 61c52c5d19be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Colors(Colors::BLACK),
    ])),
);

pub static CARD: CardDef = Printed::AyaraFirstOfLocthwain
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[
                lose_life(each_opponent(), 1),
                gain_life(you(), 1),
            ])),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLACK),
            ])),
        ]))
        .effect(&draw(you(), 1)),
    ])
    .card();
