// Generated from the card store by `just card header`: notes go below the end marker.
//! Ride Down {R}{W}
//! Instant
//!
//! Destroy target blocking creature. Creatures that were blocked by that creature this combat gain
//! trample until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RideDown
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            modify(
                Objects::BlockedEarlierBy(&target()),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
