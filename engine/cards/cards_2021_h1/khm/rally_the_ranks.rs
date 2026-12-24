// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally the Ranks {1}{W}
//! Enchantment
//!
//! As this enchantment enters, choose a creature type.
//! Creatures you control of the chosen type get +1/+1.
// End of the generated card header.
// Provisional (unread b46d64e8f782, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RallyTheRanks
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
