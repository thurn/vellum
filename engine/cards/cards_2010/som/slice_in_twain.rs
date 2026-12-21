// Generated from the card store by `just card header`: notes go below the end marker.
//! Slice in Twain {2}{G}{G}
//! Instant
//!
//! Destroy target artifact or enchantment.
//! Draw a card.
// End of the generated card header.
// Phase draft ba61558b2328: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SliceInTwain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), draw(you(), 1)]))])
    .card();
