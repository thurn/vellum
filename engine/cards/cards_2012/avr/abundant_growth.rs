// Generated from the card store by `just card header`: notes go below the end marker.
//! Abundant Growth {G}
//! Enchantment — Aura
//!
//! Enchant land
//! When this Aura enters, draw a card.
//! Enchanted land has "{T}: Add one mana of any color."
// End of the generated card header.
// Provisional (unread e0d10f1c5175, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbundantGrowth
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
