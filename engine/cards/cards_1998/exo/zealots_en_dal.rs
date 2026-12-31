// Generated from the card store by `just card header`: notes go below the end marker.
//! Zealots en-Dal {3}{W}
//! Creature — Human Soldier, 2/4
//!
//! At the beginning of your upkeep, if all nonland permanents you control are white, you gain 1
//! life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZealotsEnDal
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Not(&Filter::Colors(Colors::WHITE)),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&gain_life(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
