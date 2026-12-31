// Generated from the card store by `just card header`: notes go below the end marker.
//! Soldevi Adnate {1}{B}
//! Creature — Human Cleric, 1/2
//!
//! {T}, Sacrifice a black or artifact creature: Add an amount of {B} equal to the sacrificed
//! creature's mana value.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoldeviAdnate
    .abilities(&[Ability::mana_of(
        Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::AnyOf(&[
                Filter::All(&[creature(), Filter::Colors(Colors::BLACK)]),
                Filter::All(&[creature(), Filter::Types(Types::ARTIFACT)]),
            ])),
        ]),
        &[Term::counted(
            ManaColor::Black,
            Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
        )],
    )])
    .card();
