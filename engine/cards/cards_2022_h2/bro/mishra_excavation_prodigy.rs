// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra, Excavation Prodigy {2}{R}
//! Legendary Creature — Human Artificer, 2/1
//!
//! Haste
//! {1}, {T}, Discard a card: Draw a card.
//! Whenever you discard one or more artifact cards, add {R}{R}. This ability triggers only once
//! each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MishraExcavationProdigy
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .effect(&draw(you(), 1)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Discards,
                    vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
                )
                .whose(Players::You)
            },
        )
        .effect(&add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(2)))
        .triggers_once_each_turn(),
    ])
    .card();
