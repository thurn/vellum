// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismatic Strands {2}{W}
//! Instant
//!
//! Prevent all damage that sources of the color of your choice would deal this turn.
//! Flashback—Tap an untapped white creature you control. (You may cast this card from your
//! graveyard for its flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrismaticStrands
    .abilities(&[
        Ability::spell().effect(&prevent_all_damage_by_sources(&Filter::Chosen(
            ChosenKind::Color,
        ))),
    ])
    .casting(&[CastingOption::Flashback {
        cost: ManaCost::NONE,
        parts: &[CostPart::tap_n(
            Filter::All(&[creature(), Filter::Colors(Colors::WHITE)]),
            1,
        )],
    }])
    .card();
