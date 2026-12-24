// Generated from the card store by `just card header`: notes go below the end marker.
//! Runic Shot {W}
//! Sorcery
//!
//! Kicker {U} (You may pay an additional {U} as you cast this spell.)
//! Destroy target tapped creature. If this spell was kicked, scry 2.
// End of the generated card header.
// Provisional (unread ba2aa4c49ddf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunicShot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(Condition::Paid(CastingKind::Kicker), &scry(you(), 2)),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
