// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravitational Shift {3}{U}{U}
//! Enchantment
//!
//! Creatures with flying get +2/+0.
//! Creatures without flying get -2/-0.
// End of the generated card header.
// Provisional (unread 56f2160c366c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravitationalShift
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(-2, 0)],
        }),
    ])
    .card();
