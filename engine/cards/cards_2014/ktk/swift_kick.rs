// Generated from the card store by `just card header`: notes go below the end marker.
//! Swift Kick {3}{R}
//! Instant
//!
//! Target creature you control gets +1/+0 until end of turn. It fights target creature you don't
//! control.
// End of the generated card header.
// Provisional (unread ef120e3be61b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwiftKick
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
            modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ),
            fight(nth_target(0), nth_target(1)),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
