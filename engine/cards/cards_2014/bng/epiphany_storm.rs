// Generated from the card store by `just card header`: notes go below the end marker.
//! Epiphany Storm {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{R}, {T}, Discard a card: Draw a card."
// End of the generated card header.
// Phase draft b90bb1f8cc1b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EpiphanyStorm
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&draw(you(), 1))])
    .card();
