// Generated from the card store by `just card header`: notes go below the end marker.
//! Unnatural Aggression {2}{G}
//! Instant
//!
//! Devoid (This card has no color.)
//! Target creature you control fights target creature an opponent controls. If the creature an
//! opponent controls would die this turn, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnnaturalAggression
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Permanent, Filter::All(&[creature(), yours()])),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
            ),
        ])
        .effect(&sequence(&[
            fight(target(), nth_target(1)),
            exile_instead_if_dies_this_turn(nth_target(1)),
        ]))])
    .card();
