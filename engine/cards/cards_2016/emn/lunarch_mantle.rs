// Generated from the card store by `just card header`: notes go below the end marker.
//! Lunarch Mantle {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has "{1}, Sacrifice a permanent: This creature gains flying
//! until end of turn."
// End of the generated card header.
// Phase draft 134f9fcadf00: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LunarchMantle
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2), Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::sacrifice(Filter::Any)])).effect(
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
