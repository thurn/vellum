// Generated from the card store by `just card header`: notes go below the end marker.
//! Cultist of the Absolute {B}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own get +3/+3 and have flying, deathtouch, "Ward—Pay 3 life," and "At
//! the beginning of your upkeep, sacrifice a creature."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CultistOfTheAbsolute
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[
            Modification::ModifyPt(3, 3),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::DEATHTOUCH)),
            Modification::grant(0),
            Modification::grant(1),
        ],
    })])
    .grants(&[
        Ability::ward(Cost::of_parts(&[CostPart::Life(3)])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
