// Generated from the card store by `just card header`: notes go below the end marker.
//! Ballynock Trapper {3}{W}
//! Creature — Kithkin Soldier, 2/2
//!
//! {T}: Tap target creature.
//! Whenever you cast a white spell, you may untap this creature.
// End of the generated card header.
// Provisional (unread e1dd267bd069, rulings, ui): `just set debt` says what is left to settle.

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
