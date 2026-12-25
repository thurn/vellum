// Generated from the card store by `just card header`: notes go below the end marker.
//! Stew the Coneys {2}{G}
//! Instant
//!
//! Target creature you control deals damage equal to its power to target creature you don't
//! control. Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3
//! life.")
// End of the generated card header.
// Provisional (unread e64fd1694b59, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::StewTheConeys
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ),
        ])
        .effect(&sequence(&[
            damage_from(
                target(),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(target()),
            ),
            create_tokens(you(), &FOOD, 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card()
    .creating(&[&FOOD]);
