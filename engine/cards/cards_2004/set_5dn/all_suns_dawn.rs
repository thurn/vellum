// Generated from the card store by `just card header`: notes go below the end marker.
//! All Suns' Dawn {4}{G}
//! Sorcery
//!
//! For each color, return up to one target card of that color from your graveyard to your hand.
//! Exile All Suns' Dawn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AllSunsDawn
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to(
                1,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Colors(Colors::WHITE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to(
                1,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Colors(Colors::BLUE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to(
                1,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Colors(Colors::BLACK), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to(
                1,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Colors(Colors::RED), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to(
                1,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Colors(Colors::GREEN), Filter::Whose(&Players::You)]),
            ),
        ])
        .effect(&sequence(&[
            return_to_hand(Objects::And(
                &target(),
                &Objects::And(
                    &nth_target(1),
                    &Objects::And(
                        &nth_target(2),
                        &Objects::And(&nth_target(3), &nth_target(4)),
                    ),
                ),
            )),
            exile(this()),
        ]))])
    .card();
