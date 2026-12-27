// Generated from the card store by `just card header`: notes go below the end marker.
//! Durkwood Tracker {4}{G}
//! Creature — Giant, 4/3
//!
//! {1}{G}, {T}: If this creature is on the battlefield, it deals damage equal to its power to
//! target attacking creature. That creature deals damage equal to its power to this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DurkwoodTracker
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])))
            .effect(&if_then(
                Condition::Is(this(), Filter::InZone(Zone::Battlefield)),
                &sequence(&[
                    Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Power(Objects::This),
                    },
                    damage_from(
                        target(),
                        &Recipients::Permanents(this()),
                        Amount::Power(target()),
                    ),
                ]),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
