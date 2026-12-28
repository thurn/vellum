// Generated from the card store by `just card header`: notes go below the end marker.
//! Uncontrolled Infestation {1}{R}
//! Enchantment — Aura
//!
//! Enchant nonbasic land
//! When enchanted land becomes tapped, destroy it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UncontrolledInfestation
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(nonbasic_land())),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&destroy(that_card())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
