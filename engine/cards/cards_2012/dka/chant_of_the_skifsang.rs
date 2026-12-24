// Generated from the card store by `just card header`: notes go below the end marker.
//! Chant of the Skifsang {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -13/-0.
// End of the generated card header.
// Provisional (unread bfb47080d20a, rulings, ui): `just set debt` says what is left to settle.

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
