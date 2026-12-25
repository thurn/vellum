// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of Paradise {2}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! When this Aura enters, you gain 3 life.
//! Enchanted land has "{T}: Add two mana of any one color."
// End of the generated card header.
// Provisional (unread ea67088a3413, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiftOfParadise
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        when_enters(&gain_life(you(), 3)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(2))])
    .card();
