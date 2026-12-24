// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Brigadier {3}{W}{W}{W}
//! Creature — Bird Soldier, 3/5
//!
//! Flying
//! Other Bird creatures get +1/+1.
//! Other Soldier creatures get +1/+1.
// End of the generated card header.
// Provisional (unread 13671c5b4ffc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenBrigadier
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Bird),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Soldier),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
