// Generated from the card store by `just card header`: notes go below the end marker.
//! Humble the Brute {4}{W}
//! Instant
//!
//! Destroy target creature with power 4 or greater.
//! Investigate.(Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (unread 9f574ae80269, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::HumbleTheBrute
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
        ))
        .effect(&sequence(&[destroy(target()), investigate()]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
