// Generated from the card store by `just card header`: notes go below the end marker.
//! Famished Ghoul {3}{B}
//! Creature — Zombie, 3/2
//!
//! {1}{B}, Sacrifice this creature: Exile up to two target cards from a single graveyard.
// End of the generated card header.
// Provisional (unread c25e311d1cb1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FamishedGhoul
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::up_to(2, TargetKind::GraveyardCard, Filter::Any).same_owner())
            .effect(&exile(target())),
    ])
    .card();
