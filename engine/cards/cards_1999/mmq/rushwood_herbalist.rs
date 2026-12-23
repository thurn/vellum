// Generated from the card store by `just card header`: notes go below the end marker.
//! Rushwood Herbalist {2}{G}
//! Creature — Human Spellshaper, 2/2
//!
//! {G}, {T}, Discard a card: Regenerate target creature.
// End of the generated card header.
// Phase draft 6208c96ae668: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RushwoodHerbalist
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&regenerate(target()))])
    .card();
