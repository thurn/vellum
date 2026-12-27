// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Ignition {3}{R}{R}
//! Sorcery
//!
//! Target creature you control deals damage equal to its power to each other creature and each
//! opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandrasIgnition
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&damage_from(
            target(),
            &Recipients::Both(
                each_opponent(),
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::OneOf(&target())),
                ])),
            ),
            Amount::Power(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
