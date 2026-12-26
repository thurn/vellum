// Generated from the card store by `just card header`: notes go below the end marker.
//! Rogues' Gallery {2}{B}
//! Sorcery
//!
//! For each color, return up to one target creature card of that color from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoguesGallery
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), Filter::Colors(Colors::WHITE), yours()]),
            ),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), Filter::Colors(Colors::BLUE), yours()]),
            )
            .distinct(),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), Filter::Colors(Colors::BLACK), yours()]),
            )
            .distinct(),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), Filter::Colors(Colors::RED), yours()]),
            )
            .distinct(),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), Filter::Colors(Colors::GREEN), yours()]),
            )
            .distinct(),
        ])
        .effect(&return_to_hand(Objects::And(
            &Objects::And(&nth_target(0), &nth_target(1)),
            &Objects::And(
                &nth_target(2),
                &Objects::And(&nth_target(3), &nth_target(4)),
            ),
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
