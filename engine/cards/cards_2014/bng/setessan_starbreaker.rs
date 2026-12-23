// Generated from the card store by `just card header`: notes go below the end marker.
//! Setessan Starbreaker {3}{G}
//! Creature — Human Warrior, 2/1
//!
//! When this creature enters, you may destroy target Aura.
// End of the generated card header.
// Phase draft da09837a903a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SetessanStarbreaker
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Aura),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
