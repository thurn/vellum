// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Way {1}{G}
//! Sorcery
//!
//! Target creature you control gains vigilance and trample until end of turn. It deals damage equal
//! to its power to target creature you don't control.
// End of the generated card header.
// Provisional (unread 2ca7af40de1d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesWay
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
                &[Modification::AddKeywords(
                    Keywords::VIGILANCE.union(Keywords::TRAMPLE),
                )],
                Duration::EndOfTurn,
            ),
            damage_from(
                nth_target(0),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(nth_target(0)),
            ),
        ]))])
    .card();
