// Generated from the card store by `just card header`: notes go below the end marker.
//! Galadriel's Dismissal {W}
//! Instant
//!
//! Kicker {2}{W} (You may pay an additional {2}{W} as you cast this spell.)
//! Target creature phases out. If this spell was kicked, each creature target player controls
//! phases out instead. (Treat phased-out creatures and anything attached to them as though they
//! don't exist until their controller's next turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaladrielsDismissal
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature().unless_paid(CastingKind::Kicker),
            TargetSpec::player().if_paid(CastingKind::Kicker),
        ])
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &phase_out(permanents_controlled_by(
                &Players::Target(vellum_card::SpecIx::new(1)),
                creature(),
            )),
            &phase_out(target()),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
