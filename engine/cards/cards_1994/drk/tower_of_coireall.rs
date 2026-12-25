// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower of Coireall {2}
//! Artifact
//!
//! {T}: Target creature can't be blocked by Walls this turn.
// End of the generated card header.
// Provisional (unread e6ed80369eea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowerOfCoireall
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &blocked_by(
                target(),
                BlockedBy::Matching(&Filter::Subtype(Subtype::Wall)),
            ),
            Duration::EndOfTurn,
        ))])
    .card();
