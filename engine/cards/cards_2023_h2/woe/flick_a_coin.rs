// Generated from the card store by `just card header`: notes go below the end marker.
//! Flick a Coin {2}{R}
//! Instant
//!
//! Flick a Coin deals 1 damage to any target. You create a Treasure token. (It's an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::FlickACoin
    .abilities(&[Ability::spell()
        .says_you()
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::Stop])
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(1),
            create_tokens(you(), &TREASURE, 1),
            draw(you(), 1),
        ]))])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
