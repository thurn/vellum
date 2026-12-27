// Generated from the card store by `just card header`: notes go below the end marker.
//! Caged Sun {6}
//! Artifact
//!
//! As this artifact enters, choose a color.
//! Creatures you control of the chosen color get +1/+1.
//! Whenever a land's ability causes you to add one or more mana of the chosen color, add an
//! additional one mana of that color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CagedSun
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Chosen(ChosenKind::Color),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::mana_change(&ManaChange::AddsChosenColor {
            source: Filter::Types(Types::LAND),
        }),
    ])
    .card();
