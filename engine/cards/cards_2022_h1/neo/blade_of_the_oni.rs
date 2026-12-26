// Generated from the card store by `just card header`: notes go below the end marker.
//! Blade of the Oni {1}{B}
//! Artifact Creature — Equipment Demon, 3/1
//!
//! Menace
//! Equipped creature has base power and toughness 5/5, has menace, and is a black Demon in addition
//! to its other colors and types.
//! Reconfigure {2}{B}{B} ({2}{B}{B}: Attach to target creature you control; or unattach from a
//! creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladeOfTheOni
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                Modification::AddKeywords(Keywords::MENACE),
                Modification::AddColors(Colors::BLACK),
                Modification::AddSubtype(Subtype::Demon),
            ],
        }),
        Ability::reconfigure_attach(mana("{2}{B}{B}")),
        Ability::reconfigure_unattach(mana("{2}{B}{B}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
