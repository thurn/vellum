// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Vanguard {W}
//! Creature — Cat Soldier, 1/1
//!
//! At the beginning of combat on your turn, if you control three or more creatures, this creature
//! gets +1/+1 until end of turn and you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninVanguard
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&sequence(&[
                modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
                gain_life(you(), 1),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
