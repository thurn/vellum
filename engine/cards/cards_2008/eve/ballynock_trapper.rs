// Generated from the card store by `just card header`: notes go below the end marker.
//! Ballynock Trapper {3}{W}
//! Creature — Kithkin Soldier, 2/2
//!
//! {T}: Tap target creature.
//! Whenever you cast a white spell, you may untap this creature.
// End of the generated card header.
// Phase draft e1dd267bd069: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BallynockTrapper
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::WHITE)))
            .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .card();
