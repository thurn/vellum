// Generated from the card store by `just card header`: notes go below the end marker.
//! Applied Biomancy {G}{U}
//! Instant
//!
//! Choose one or both —
//! • Target creature gets +1/+1 until end of turn.
//! • Return target creature to its owner's hand.
// End of the generated card header.
// Phase draft 5546a911780c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AppliedBiomancy
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::range(1, 2),
        repeat: false,
        extra: None,
        modes: &[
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
        spree: false,
    })])
    .card();
