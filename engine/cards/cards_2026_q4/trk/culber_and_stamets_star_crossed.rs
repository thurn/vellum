// Generated from the card store by `just card header`: notes go below the end marker.
//! Culber and Stamets, Star-Crossed {3}{G}
//! Legendary Creature — Human Doctor Artificer, 3/4
//!
//! When Culber and Stamets enter, choose one —
//! • Put a +1/+1 counter on target creature.
//! • Add two mana of any one color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CulberAndStametsStarCrossed
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &add_counters(target(), CounterKind::PlusOne, 1),
                &[TargetSpec::creature()],
            ),
            Mode::new(&add_mana_of_one_color(you(), Amount::Fixed(2)), &[]),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
