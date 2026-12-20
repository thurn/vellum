// Generated from the card store by `just card header`: notes go below the end marker.
//! Dismantling Blow {2}{W}
//! Instant
//!
//! Kicker {2}{U} (You may pay an additional {2}{U} as you cast this spell.)
//! Destroy target artifact or enchantment. If this spell was kicked, draw two cards.
// End of the generated card header.
// Phase draft a0bd31f3325f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DismantlingBlow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(Condition::Paid(CastingKind::Kicker), &draw(you(), 2)),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
