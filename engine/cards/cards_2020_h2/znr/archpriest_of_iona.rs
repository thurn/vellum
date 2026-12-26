// Generated from the card store by `just card header`: notes go below the end marker.
//! Archpriest of Iona {W}
//! Creature — Human Cleric, */2
//!
//! Archpriest of Iona's power is equal to the number of creatures in your party. (Your party
//! consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
//! At the beginning of combat on your turn, if you have a full party, target creature gets +1/+1
//! and gains flying until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchpriestOfIona
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Party(Players::You))],
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Party(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
