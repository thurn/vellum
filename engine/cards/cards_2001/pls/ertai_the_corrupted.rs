// Generated from the card store by `just card header`: notes go below the end marker.
//! Ertai, the Corrupted {2}{W}{U}{B}
//! Legendary Creature — Phyrexian Human Wizard, 3/4
//!
//! {U}, {T}, Sacrifice a creature or enchantment: Counter target spell.
// End of the generated card header.
// Provisional (unread bd7883ec9701, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErtaiTheCorrupted
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ])),
        ],
    ))
    .target(&TargetSpec::spell())
    .effect(&counter(target()))])
    .card();
