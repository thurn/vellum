// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdant Field {2}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}: Target creature gets +1/+1 until end of turn."
// End of the generated card header.
// Provisional (unread 0604b8dd578b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VerdantField
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
