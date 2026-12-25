// Generated from the card store by `just card header`: notes go below the end marker.
//! Shared Triumph {1}{W}
//! Enchantment
//!
//! As this enchantment enters, choose a creature type.
//! Creatures of the chosen type get +1/+1.
// End of the generated card header.
// Provisional (unread 8940257b4fed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SharedTriumph
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
