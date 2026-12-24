// Generated from the card store by `just card header`: notes go below the end marker.
//! Clockwork Drawbridge {W}
//! Artifact Creature — Wall, 0/3
//!
//! Defender
//! {2}{W}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread d976af585713, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClockworkDrawbridge
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
