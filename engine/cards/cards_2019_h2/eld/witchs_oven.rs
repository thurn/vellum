// Generated from the card store by `just card header`: notes go below the end marker.
//! Witch's Oven {1}
//! Artifact
//!
//! {T}, Sacrifice a creature: Create a Food token. If the sacrificed creature's toughness was 4 or
//! greater, create two Food tokens instead. (They're artifacts with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::WitchsOven
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(creature()),
    ]))
    .effect(&if_else(
        Condition::Compare(
            Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ),
        &create_tokens(you(), &FOOD, 2),
        &create_tokens(you(), &FOOD, 1),
    ))])
    .card()
    .creating(&[&FOOD]);
