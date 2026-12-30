// Generated from the card store by `just card header`: notes go below the end marker.
//! Gauntlet of Might {4}
//! Artifact
//!
//! Red creatures get +1/+1.
//! Whenever a Mountain is tapped for mana, its controller adds an additional {R}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GauntletOfMight
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::RED),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::mana_change(&ManaChange::adds(
            Tapped::ForItsController(Filter::Subtype(Subtype::Mountain)),
            Added::Of(ManaSet::one(ManaColor::Red)),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
