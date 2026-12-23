// Generated from the card store by `just card header`: notes go below the end marker.
//! War Balloon {2}{R}
//! Artifact — Vehicle, 4/3
//!
//! Flying
//! {1}: Put a fire counter on this Vehicle.
//! As long as this Vehicle has three or more fire counters on it, it's an artifact creature.
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarBalloon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&add_counters(
            this(),
            CounterKind::Fire,
            1,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Fire),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[Modification::AddTypes(Types::CREATURE)],
        }),
        Ability::crew(3),
    ])
    .card();
