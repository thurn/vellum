// Generated from the card store by `just card header`: notes go below the end marker.
//! Footfall Crater {R}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}: Target creature gains trample and haste until end of turn."
//! Cycling {1} ({1}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread c149e23d787e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FootfallCrater
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::cycling(mana("{1}")),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(
                Keywords::TRAMPLE.union(Keywords::HASTE),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
