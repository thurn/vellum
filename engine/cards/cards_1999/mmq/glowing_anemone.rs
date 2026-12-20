// Generated from the card store by `just card header`: notes go below the end marker.
//! Glowing Anemone {3}{U}
//! Creature — Jellyfish Beast, 1/3
//!
//! When this creature enters, you may return target land to its owner's hand.
// End of the generated card header.
// Phase draft dfa80045632a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlowingAnemone
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
