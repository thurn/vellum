// Generated from the card store by `just card header`: notes go below the end marker.
//! Goham Djinn {5}{B}
//! Creature — Djinn, 5/5
//!
//! {1}{B}: Regenerate this creature.
//! This creature gets -2/-2 as long as black is the most common color among all permanents or is
//! tied for most common.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GohamDjinn
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::MostCommonColor(Colors::BLACK)),
            modifications: &[Modification::ModifyPt(-2, -2)],
        }),
    ])
    .card();
