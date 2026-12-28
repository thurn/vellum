// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinding Powder {1}
//! Artifact — Equipment
//!
//! Equipped creature has "Unattach Blinding Powder: Prevent all combat damage that would be dealt
//! to this creature this turn."
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindingPowder
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[
        Ability::activated(Cost::of_parts(&[CostPart::unattach_granter()]))
            .effect(&prevent_all_combat_damage(this(), PreventSide::To)),
    ])
    .card();
