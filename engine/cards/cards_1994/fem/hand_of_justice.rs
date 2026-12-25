// Generated from the card store by `just card header`: notes go below the end marker.
//! Hand of Justice {5}{W}
//! Creature — Avatar, 2/6
//!
//! {T}, Tap three untapped white creatures you control: Destroy target creature.
// End of the generated card header.
// Provisional (unread ce7fcd92c15a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::HandOfJustice
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Colors(Colors::WHITE),
                ]),
                other: false,
                measure: Measure::Count(3),
            },
        ),
    ]))
    .target(&TargetSpec::creature())
    .effect(&destroy(target()))])
    .card();
