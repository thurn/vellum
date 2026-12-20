// Generated from the card store by `just card header`: notes go below the end marker.
//! Chant of the Skifsang {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -13/-0.
// End of the generated card header.
// Phase draft bfb47080d20a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChantOfTheSkifsang
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-13, 0)],
        }),
    ])
    .card();
