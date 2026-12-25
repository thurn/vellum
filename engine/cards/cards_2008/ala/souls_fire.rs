// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul's Fire {2}{R}
//! Instant
//!
//! Target creature you control deals damage equal to its power to any target.
// End of the generated card header.
// Provisional (unread 7d67b0843bcd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SoulsFire
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::any_target(),
        ])
        .effect(&damage_from(
            target(),
            &Recipients::target(SpecIx::new(1)),
            Amount::Power(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
