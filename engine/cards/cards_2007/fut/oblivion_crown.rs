// Generated from the card store by `just card header`: notes go below the end marker.
//! Oblivion Crown {1}{B}
//! Enchantment — Aura
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Enchant creature
//! Enchanted creature has "Discard a card: This creature gets +1/+1 until end of turn."
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OblivionCrown
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::activated(Cost::of(ManaCost::NONE, &[CostPart::discard(Filter::Any)])).effect(
            &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
        ),
    ])
    .card();
