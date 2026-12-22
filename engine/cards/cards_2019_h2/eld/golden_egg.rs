// Generated from the card store by `just card header`: notes go below the end marker.
//! Golden Egg {2}
//! Artifact — Food
//!
//! When this artifact enters, draw a card.
//! {1}, {T}, Sacrifice this artifact: Add one mana of any color.
//! {2}, {T}, Sacrifice this artifact: You gain 3 life.
// End of the generated card header.
// Phase draft d632f7229653: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldenEgg
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]),
            ManaSet::any_color(1),
        ),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();
