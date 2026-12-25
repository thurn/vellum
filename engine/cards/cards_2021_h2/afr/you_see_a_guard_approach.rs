// Generated from the card store by `just card header`: notes go below the end marker.
//! You See a Guard Approach {U}
//! Instant
//!
//! Choose one —
//! • Distract the Guard — Tap target creature.
//! • Hide — Target creature you control gains hexproof until end of turn. (It can't be the target
//! of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (unread a9ba90b19ca2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YouSeeAGuardApproach
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&Effect::Tap(target()), &[TargetSpec::creature()])
            .costed(ManaCost::NONE, Some("Distract the Guard")),
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )],
        )
        .costed(ManaCost::NONE, Some("Hide")),
    ]))])
    .card();
