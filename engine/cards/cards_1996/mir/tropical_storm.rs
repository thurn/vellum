// Generated from the card store by `just card header`: notes go below the end marker.
//! Tropical Storm {X}{G}
//! Sorcery
//!
//! Tropical Storm deals X damage to each creature with flying and 1 additional damage to each blue
//! creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FLYING: Filter = Filter::Keywords(Keywords::FLYING);
const BLUE: Filter = Filter::Colors(Colors::BLUE);

pub static CARD: CardDef = Printed::TropicalStorm
    .abilities(&[
        Ability::spell().effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: Objects::This,
            parts: &[
                (
                    Recipients::Permanents(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        FLYING,
                        Filter::Not(&BLUE),
                    ]))),
                    Amount::X,
                ),
                (
                    Recipients::Permanents(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        FLYING,
                        BLUE,
                    ]))),
                    Amount::Plus(1, &Amount::X),
                ),
                (
                    Recipients::Permanents(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        BLUE,
                        Filter::Not(&FLYING),
                    ]))),
                    Amount::Fixed(1),
                ),
            ],
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
