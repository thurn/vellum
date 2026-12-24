// Generated from the card store by `just card header`: notes go below the end marker.
//! Foul Presence {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -1/-1 and has "{T}: Target creature gets -1/-1 until end of turn."
// End of the generated card header.
// Provisional (unread b638c25c9bea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoulPresence
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1), Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))])
    .card();
