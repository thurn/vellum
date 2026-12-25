// Generated from the card store by `just card header`: notes go below the end marker.
//! Watertrap Weaver {2}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! When this creature enters, tap target creature an opponent controls. That creature doesn't untap
//! during its controller's next untap step.
// End of the generated card header.
// Provisional (unread e93db4c9f75f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WatertrapWeaver
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
        ]))])
    .card();
