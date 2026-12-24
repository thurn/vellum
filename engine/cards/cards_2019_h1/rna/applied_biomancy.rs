// Generated from the card store by `just card header`: notes go below the end marker.
//! Applied Biomancy {G}{U}
//! Instant
//!
//! Choose one or both —
//! • Target creature gets +1/+1 until end of turn.
//! • Return target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 21385cea944a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AppliedBiomancy
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(&return_to_hand(target()), &[TargetSpec::creature()]),
        ],
    ))])
    .card();
