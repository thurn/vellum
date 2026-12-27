// Generated from the card store by `just card header`: notes go below the end marker.
//! Gauntlet of Power {5}
//! Artifact
//!
//! As this artifact enters, choose a color.
//! Creatures of the chosen color get +1/+1.
//! Whenever a basic land is tapped for mana of the chosen color, its controller adds an additional
//! one mana of that color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GauntletOfPower
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::Color),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::mana_change(&ManaChange::AddsWhenTappedForChosenColor {
            tapped: Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ]),
        }),
    ])
    .card();
