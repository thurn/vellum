// Generated from the card store by `just card header`: notes go below the end marker.
//! Deceive the Messenger {U}
//! Instant
//!
//! Target creature gets -3/-0 until end of turn.
//! Amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an Orc. If you don't
//! control an Army, create a 0/0 black Orc Army creature token first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeceiveTheMessenger
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-3, 0)],
                Duration::EndOfTurn,
            ),
            amass(crate::tokens::ORCS, 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
