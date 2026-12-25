// Generated from the card store by `just card header`: notes go below the end marker.
//! Brightmare {2}{W}
//! Creature — Unicorn, 2/3
//!
//! When this creature enters, tap up to one target creature. You gain life equal to that creature's
//! power.
// End of the generated card header.
// Provisional (unread 552a247c752e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Brightmare
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::Power(target()),
            },
        ]))])
    .card();
