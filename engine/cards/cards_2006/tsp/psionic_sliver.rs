// Generated from the card store by `just card header`: notes go below the end marker.
//! Psionic Sliver {4}{U}
//! Creature — Sliver, 2/2
//!
//! All Sliver creatures have "{T}: This creature deals 2 damage to any target and 3 damage to
//! itself."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsionicSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .wordings(&[Wording::of_grant(0)])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target_and_itself::<2, 3>())])
    .card();
