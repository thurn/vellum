// Generated from the card store by `just card header`: notes go below the end marker.
//! War Machine, James Rhodes {3}{W/U}
//! Legendary Artifact Creature — Human Hero, 3/2
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Whenever War Machine attacks, tap up to one target creature.
// End of the generated card header.
// Provisional (unread 43221988e314, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarMachineJamesRhodes
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
