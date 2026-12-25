// Generated from the card store by `just card header`: notes go below the end marker.
//! Ice Cream Kitty {1}{B/G}
//! Artifact Creature — Food Cat Mutant, 1/3
//!
//! {2}, Sacrifice another creature or token: Draw a card. Activate only as a sorcery.
//! {2}, {T}, Sacrifice this creature: You gain 3 life.
// End of the generated card header.
// Provisional (unread 4585ecc65fa1, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IceCreamKitty
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice_another(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Token,
            ]))],
        ))
        .as_a_sorcery()
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();
