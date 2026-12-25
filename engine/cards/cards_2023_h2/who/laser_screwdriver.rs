// Generated from the card store by `just card header`: notes go below the end marker.
//! Laser Screwdriver {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {1}, {T}: Tap target artifact.
//! {2}, {T}: Surveil 1. (Look at the top card of your library. You may put that card into your
//! graveyard.)
//! {3}, {T}: Goad target creature. (Until your next turn, it attacks each combat if able and
//! attacks a player other than you if able.)
// End of the generated card header.
// Provisional (unread a8d81c98b029, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LaserScrewdriver
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&Effect::Tap(target())),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&surveil(you(), 1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&goad(target())),
    ])
    .card();
