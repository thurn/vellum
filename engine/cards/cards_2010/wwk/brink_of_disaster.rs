// Generated from the card store by `just card header`: notes go below the end marker.
//! Brink of Disaster {2}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature or land
//! When enchanted permanent becomes tapped, destroy it.
// End of the generated card header.
// Provisional (unread f3c742e92356, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrinkOfDisaster
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::LAND),
        ]))),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&destroy(that_card())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
