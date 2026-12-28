// Generated from the card store by `just card header`: notes go below the end marker.
//! Riptide Chronologist {3}{U}{U}
//! Creature — Human Wizard, 1/3
//!
//! {U}, Sacrifice this creature: Untap all creatures of the creature type of your choice.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiptideChronologist
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::SACRIFICE])).effect(&sequence(&[
            choose_value(you(), ChosenKind::CreatureType),
            Effect::Untap(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::CreatureType),
            ]))),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
