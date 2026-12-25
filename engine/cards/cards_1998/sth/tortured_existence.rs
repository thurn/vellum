// Generated from the card store by `just card header`: notes go below the end marker.
//! Tortured Existence {B}
//! Enchantment
//!
//! {B}, Discard a creature card: Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread d4ee03fb24d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TorturedExistence
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::discard(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    ))
    .effect(&return_to_hand(target()))])
    .card();
