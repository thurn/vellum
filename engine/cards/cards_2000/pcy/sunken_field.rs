// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunken Field {1}{U}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}: Counter target spell unless its controller pays {1}."
// End of the generated card header.
// Provisional (unread 7f4c6257dfde, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunkenField
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{1}")))])
    .card();
