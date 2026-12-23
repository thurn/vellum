// Generated from the card store by `just card header`: notes go below the end marker.
//! Simic Charm {G}{U}
//! Instant
//!
//! Choose one —
//! • Target creature gets +3/+3 until end of turn.
//! • Permanents you control gain hexproof until end of turn.
//! • Return target creature to its owner's hand.
// End of the generated card header.
// Phase draft bd27a19f9024: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimicCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                permanents(Filter::Whose(&Players::You)),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(&return_to_hand(target()), &[TargetSpec::creature()]),
    ]))])
    .card();
