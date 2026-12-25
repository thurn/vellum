// Generated from the card store by `just card header`: notes go below the end marker.
//! Malakir Soothsayer {4}{B}
//! Creature — Vampire Shaman Ally, 4/4
//!
//! Cohort — {T}, Tap an untapped Ally you control: You draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (unread 61e03d553bb9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::MalakirSoothsayer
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
    .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .flavor_words(&[FlavorWord::new(0, "Cohort")])
    .card();
