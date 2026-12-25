// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Mariner {2}{U}
//! Creature — Elf Pilot, 3/2
//!
//! Whenever this creature attacks, scry 1.
//! Whenever you scry, tap up to X target nonland permanents, where X is the number of cards looked
//! at while scrying this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SCRY_TRIGGER: Trigger = Trigger::scries(Players::You);
const NONLAND_PERMANENT: TargetSpec = TargetSpec::up_to_carried(TargetKind::Permanent, nonland());

pub static CARD: CardDef = Printed::ElvishMariner
    .abilities(&[
        whenever_attacks(&scry(you(), 1)),
        Ability::triggered(&SCRY_TRIGGER)
            .target(&NONLAND_PERMANENT)
            .effect(&Effect::Tap(target())),
    ])
    .card();
