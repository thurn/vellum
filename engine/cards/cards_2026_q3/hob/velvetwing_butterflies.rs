// Generated from the card store by `just card header`: notes go below the end marker.
//! Velvetwing Butterflies {2}{W}
//! Creature — Insect, 2/2
//!
//! Flying
//!
//! Gaze in Wonder {1}{W}
//! Instant — Adventure
//!
//! Tap one or two target creatures. (Then exile this card. You may cast the creature later from
//! exile.)
// End of the generated card header.
// Provisional (unread b1aa6dc82ffb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::VelvetwingButterflies,
    PrintedShape::VelvetwingButterflies,
    &[
        Printed::VelvetwingButterflies.keywords(Keywords::FLYING),
        Printed::GazeInWonder.abilities(&[Ability::spell()
            .target(&TargetSpec::creature().range(1, 2))
            .effect(&Effect::Tap(target()))]),
    ],
);
