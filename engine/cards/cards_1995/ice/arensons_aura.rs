// Generated from the card store by `just card header`: notes go below the end marker.
//! Arenson's Aura {2}{W}
//! Enchantment
//!
//! {W}, Sacrifice an enchantment: Destroy target enchantment.
//! {3}{U}{U}: Counter target enchantment spell.
// End of the generated card header.
// Phase draft 7a0a8e85bf67: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArensonsAura
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{W}"),
            &[CostPart::sacrifice(Filter::Types(Types::ENCHANTMENT))],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target())),
        Ability::activated(Cost::mana(mana("{3}{U}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&counter(target())),
    ])
    .card();
