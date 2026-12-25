// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistfolk {U}{U}
//! Creature — Illusion, 1/2
//!
//! {U}: Counter target spell that targets this creature.
// End of the generated card header.
// Provisional (unread a4191f2dd577, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mistfolk
    .abilities(&[Ability::activated(Cost::mana(mana("{U}")))
        .target(&TargetSpec::one(TargetKind::Spell, targets_this()))
        .effect(&counter(target()))])
    .card();
