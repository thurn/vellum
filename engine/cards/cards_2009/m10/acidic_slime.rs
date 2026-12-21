// Generated from the card store by `just card header`: notes go below the end marker.
//! Acidic Slime {3}{G}{G}
//! Creature — Ooze, 2/2
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! When this creature enters, destroy target artifact, enchantment, or land.
// End of the generated card header.
// Phase draft e8a33efd8186: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcidicSlime
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::Types(Types::LAND),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
