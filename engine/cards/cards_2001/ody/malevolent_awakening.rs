// Generated from the card store by `just card header`: notes go below the end marker.
//! Malevolent Awakening {1}{B}{B}
//! Enchantment
//!
//! {1}{B}{B}, Sacrifice a creature: Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread d9a33a74c8db, rulings, ui): `just set debt` says what is left to settle.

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
