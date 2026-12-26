// Generated from the card store by `just card header`: notes go below the end marker.
//! Pack Leader {1}{W}
//! Creature — Dog, 2/2
//!
//! Other Dogs you control get +1/+1.
//! Whenever this creature attacks, prevent all combat damage that would be dealt this turn to Dogs
//! you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PackLeader
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Dog),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        whenever_attacks(&prevent_all_combat_damage(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Dog),
                Filter::Whose(&Players::You),
            ])),
            PreventSide::To,
        )),
    ])
    .card();
