// Generated from the card store by `just card header`: notes go below the end marker.
//! Sheltered Aerie {2}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}: Add two mana of any one color."
// End of the generated card header.
// Provisional (unread 91fc51075181, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShelteredAerie
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(2))])
    .card();
