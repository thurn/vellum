// Generated from the card store by `just card header`: notes go below the end marker.
//! Razor Boomerang {3}
//! Artifact — Equipment
//!
//! Equipped creature has "{T}, Unattach Razor Boomerang: It deals 1 damage to any target. Return
//! Razor Boomerang to its owner's hand."
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::RazorBoomerang
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::unattach_granter(),
    ]))
    .target(&TargetSpec::any_target())
    .effect(&sequence(&[
        damage_from(
            granter(),
            &Recipients::target(SpecIx::new(0)),
            Amount::Fixed(1),
        ),
        return_to_hand(granter()),
    ]))])
    .card();
