// Generated from the card store by `just card header`: notes go below the end marker.
//! Zulaport Chainmage {3}{B}
//! Creature — Human Shaman Ally, 4/2
//!
//! Cohort — {T}, Tap an untapped Ally you control: Target opponent loses 2 life.
// End of the generated card header.
// Provisional (unread ba9f2f1ec6c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::ZulaportChainmage
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Ally),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        ),
    ]))
    .target(&TargetSpec::opponent())
    .effect(&lose_life(target_player(), 2))])
    .flavor_words(&[FlavorWord::new(0, "Cohort")])
    .card();
