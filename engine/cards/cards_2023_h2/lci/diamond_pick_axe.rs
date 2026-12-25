// Generated from the card store by `just card header`: notes go below the end marker.
//! Diamond Pick-Axe {R}
//! Artifact — Equipment
//!
//! Indestructible (Effects that say "destroy" don't destroy this Equipment.)
//! Equipped creature gets +1/+1 and has "Whenever this creature attacks, create a Treasure token."
//! (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
//! Equip {2}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::DiamondPickAxe
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[whenever_attacks(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
