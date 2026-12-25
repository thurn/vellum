// Generated from the card store by `just card header`: notes go below the end marker.
//! Akoum Flameseeker {2}{R}
//! Creature — Human Shaman Ally, 3/2
//!
//! Cohort — {T}, Tap an untapped Ally you control: Discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 371ae0ea8f91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::AkoumFlameseeker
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
    .effect(&sequence(&[
        discard(you(), 1),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Cohort")])
    .card();
