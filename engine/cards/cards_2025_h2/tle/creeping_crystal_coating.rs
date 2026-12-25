// Generated from the card store by `just card header`: notes go below the end marker.
//! Creeping Crystal Coating {2}{G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +0/+3 and has "Whenever this creature attacks, create a Food token."
//! (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (unread 0b2b6211c763, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::CreepingCrystalCoating
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 3), Modification::grant(0)],
        }),
    ])
    .grants(&[whenever_attacks(&create_tokens(you(), &FOOD, 1))])
    .card()
    .creating(&[&FOOD]);
