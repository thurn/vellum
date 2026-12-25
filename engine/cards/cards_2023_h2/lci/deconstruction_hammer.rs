// Generated from the card store by `just card header`: notes go below the end marker.
//! Deconstruction Hammer {W}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has "{3}, {T}, Sacrifice Deconstruction Hammer: Destroy target
//! artifact or enchantment."
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeconstructionHammer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .grants(&[Ability::activated(Cost::of(
        mana("{3}"),
        &[CostPart::TAP, CostPart::sacrifice_granter()],
    ))
    .target(&TargetSpec::permanent(Filter::Types(
        Types::ARTIFACT.union(Types::ENCHANTMENT),
    )))
    .effect(&destroy(target()))])
    .card();
