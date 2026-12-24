// Generated from the card store by `just card header`: notes go below the end marker.
//! Mortiphobia {1}{B}{B}
//! Enchantment
//!
//! {1}{B}, Discard a card: Exile target card from a graveyard.
//! {1}{B}, Sacrifice this enchantment: Exile target card from a graveyard.
// End of the generated card header.
// Phase draft 258b1566f5e7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mortiphobia
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::discard(Filter::Any)]))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile(target())),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile(target())),
    ])
    .card();
