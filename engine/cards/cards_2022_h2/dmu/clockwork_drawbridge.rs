// Generated from the card store by `just card header`: notes go below the end marker.
//! Clockwork Drawbridge {W}
//! Artifact Creature — Wall, 0/3
//!
//! Defender
//! {2}{W}, {T}: Tap target creature.
// End of the generated card header.
// Phase draft d976af585713: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClockworkDrawbridge
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
