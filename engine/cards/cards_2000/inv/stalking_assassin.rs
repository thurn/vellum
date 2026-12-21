// Generated from the card store by `just card header`: notes go below the end marker.
//! Stalking Assassin {1}{U}{B}
//! Creature — Human Assassin, 1/1
//!
//! {3}{U}, {T}: Tap target creature.
//! {3}{B}, {T}: Destroy target tapped creature.
// End of the generated card header.
// Phase draft 882f827b8efb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StalkingAssassin
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
        Ability::activated(Cost::of(mana("{3}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
