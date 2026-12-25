// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Emissary {2}{R}
//! Creature — Human Wizard, 1/1
//!
//! Kicker {1}{B} (You may pay an additional {1}{B} as you cast this spell.)
//! When this creature enters, if it was kicked, destroy target nonblack creature. It can't be
//! regenerated.
// End of the generated card header.
// Provisional (unread 9a33ff235593, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivanEmissary
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
