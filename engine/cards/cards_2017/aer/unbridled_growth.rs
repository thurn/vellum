// Generated from the card store by `just card header`: notes go below the end marker.
//! Unbridled Growth {G}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}: Add one mana of any color."
//! Sacrifice this Aura: Draw a card.
// End of the generated card header.
// Provisional (unread eb6d81feca06, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnbridledGrowth
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
