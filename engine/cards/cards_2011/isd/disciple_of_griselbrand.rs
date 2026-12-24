// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of Griselbrand {1}{B}
//! Creature — Human Cleric, 1/1
//!
//! {1}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness.
// End of the generated card header.
// Provisional (unread 1520b7ba7b17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscipleOfGriselbrand
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
    })])
    .card();
