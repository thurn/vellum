// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinning Wheel {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {5}, {T}: Tap target creature.
// End of the generated card header.
// Phase draft 157807fbb2c4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinningWheel
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
