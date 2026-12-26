// Generated from the card store by `just card header`: notes go below the end marker.
//! Kagemaro, First to Suffer {3}{B}{B}
//! Legendary Creature — Demon Spirit, */*
//!
//! Kagemaro's power and toughness are each equal to the number of cards in your hand.
//! {B}, Sacrifice Kagemaro: All creatures get -X/-X until end of turn, where X is the number of
//! cards in your hand.
// End of the generated card header.
// Provisional (unread b8494e798043, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KagemaroFirstToSuffer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&hand_of(&Players::You)),
                &Amount::Count(&hand_of(&Players::You)),
            )],
        }),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::SACRIFICE]))
            .where_x()
            .effect(&modify(
                permanents(Filter::Types(Types::CREATURE)),
                &[Modification::minus_pt_by(
                    &Amount::Count(&hand_of(&Players::You)),
                    &Amount::Count(&hand_of(&Players::You)),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
