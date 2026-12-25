// Generated from the card store by `just card header`: notes go below the end marker.
//! Blight {B}{B}
//! Enchantment — Aura
//!
//! Enchant land
//! When enchanted land becomes tapped, destroy it.
// End of the generated card header.
// Provisional (unread c8f710f54466, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Blight
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&destroy(that_card())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
