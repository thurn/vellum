// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra's Groundbreaker {4}
//! Artifact
//!
//! {T}, Sacrifice this artifact: Target land becomes a 3/3 artifact creature that's still a land.
//! (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (unread 0d433e720986, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MishrasGroundbreaker
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
            ],
            Duration::Indefinite,
        ))])
    .card();
