// Generated from the card store by `just card header`: notes go below the end marker.
//! Flywheel Racer {2}
//! Artifact — Vehicle, 3/2
//!
//! Vigilance
//! {T}: Add one mana of any color. Activate only if this permanent is a creature.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlywheelRacer
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)).only_if(&Condition::Is(
            Objects::This,
            Filter::Types(Types::CREATURE),
        )),
        Ability::crew(1),
    ])
    .card();
