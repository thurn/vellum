// Generated from the card store by `just card header`: notes go below the end marker.
//! Spurred Wolverine {4}{R}
//! Creature — Wolverine Beast, 3/2
//!
//! Tap two untapped Beasts you control: Target creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread a39f588d2198, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SpurredWolverine
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Beast),
                Filter::Whose(&Players::You),
            ]),
            other: false,
            measure: Measure::Count(2),
        },
    )]))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();
