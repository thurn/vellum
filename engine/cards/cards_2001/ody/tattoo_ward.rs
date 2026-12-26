// Generated from the card store by `just card header`: notes go below the end marker.
//! Tattoo Ward {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has protection from enchantments. This effect doesn't remove
//! this Aura.
//! Sacrifice this Aura: Destroy target enchantment.
// End of the generated card header.
// Provisional (unread 775c5e68f174, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TattooWard
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddProtection(Protection::Sparing(
                    &Protection::From(&Filter::Types(Types::ENCHANTMENT)),
                    SparedAuras::This,
                )),
            ],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&destroy(target())),
    ])
    .card();
