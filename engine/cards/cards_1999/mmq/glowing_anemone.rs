// Generated from the card store by `just card header`: notes go below the end marker.
//! Glowing Anemone {3}{U}
//! Creature — Jellyfish Beast, 1/3
//!
//! When this creature enters, you may return target land to its owner's hand.
// End of the generated card header.
// Provisional (unread dfa80045632a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlowingAnemone
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
