// Generated from the card store by `just card header`: notes go below the end marker.
//! Malevolent Awakening {1}{B}{B}
//! Enchantment
//!
//! {1}{B}{B}, Sacrifice a creature: Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Phase draft d9a33a74c8db: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalevolentAwakening
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    ))
    .effect(&return_to_hand(target()))])
    .card();
