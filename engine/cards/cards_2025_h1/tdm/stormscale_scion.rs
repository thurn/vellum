// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormscale Scion {4}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Other Dragons you control get +1/+1.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn. Copies become
//! tokens.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormscaleScion
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Dragon),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::storm(),
    ])
    .card();
