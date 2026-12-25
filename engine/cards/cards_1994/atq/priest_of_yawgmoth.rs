// Generated from the card store by `just card header`: notes go below the end marker.
//! Priest of Yawgmoth {1}{B}
//! Creature — Phyrexian Human Cleric, 1/2
//!
//! {T}, Sacrifice an artifact: Add an amount of {B} equal to the sacrificed artifact's mana value.
// End of the generated card header.
// Provisional (unread 081c6a8c6f9b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriestOfYawgmoth
    .abilities(&[Ability::mana_of(
        Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
        ]),
        &[Term::counted(
            ManaColor::Black,
            Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
        )],
    )])
    .card();
