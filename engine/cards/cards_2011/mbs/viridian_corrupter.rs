// Generated from the card store by `just card header`: notes go below the end marker.
//! Viridian Corrupter {1}{G}{G}
//! Creature — Phyrexian Elf Shaman, 2/2
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! When this creature enters, destroy target artifact.
// End of the generated card header.
// Phase draft d747d2ffda7d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViridianCorrupter
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .card();
