// Generated from the card store by `just card header`: notes go below the end marker.
//! Enfeeblement {B}{B}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! Enchanted creature gets -2/-2.
// End of the generated card header.
// Provisional (unread 9db756b5c48b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Enfeeblement
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-2, -2)],
        }),
    ])
    .card();
