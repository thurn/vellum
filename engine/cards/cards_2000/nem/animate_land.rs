// Generated from the card store by `just card header`: notes go below the end marker.
//! Animate Land {G}
//! Instant
//!
//! Until end of turn, target land becomes a 3/3 creature that's still a land.
// End of the generated card header.
// Provisional (unread d2e2f900e119, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnimateLand
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::AddTypes(Types::CREATURE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
