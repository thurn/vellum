// Generated from the card store by `just card header`: notes go below the end marker.
//! Defend the Rider {G}
//! Instant
//!
//! Choose one —
//! • Target permanent you control gains hexproof and indestructible until end of turn.
//! • Create a 1/1 colorless Pilot creature token with "This token saddles Mounts and crews Vehicles
//! as though its power were 2 greater."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::PILOT;

pub static CARD: CardDef = Printed::DefendTheRider
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::one(TargetKind::Permanent, yours())],
        ),
        Mode::new(&create_tokens(you(), &PILOT, 1), &[]),
    ]))])
    .card()
    .creating(&[&PILOT]);
