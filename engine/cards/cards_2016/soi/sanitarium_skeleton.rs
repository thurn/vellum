// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanitarium Skeleton {B}
//! Creature — Skeleton, 1/2
//!
//! {2}{B}: Return this card from your graveyard to your hand.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanitariumSkeleton
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}")))
        .in_graveyard()
        .effect(&return_to_hand(this()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
