// Generated from the card store by `just card header`: notes go below the end marker.
//! Quiet Speculation {1}{U}
//! Sorcery
//!
//! Search target player's library for up to three cards with flashback and put them into that
//! player's graveyard. Then the player shuffles.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuietSpeculation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::SearchZones {
            searcher: Players::You,
            owner: &target_player(),
            zones: &[Zone::Library],
            filter: Filter::HasFlashback,
            count: Amount::Fixed(3),
            found: Found::IntoGraveyard,
            either: false,
        })])
    .card();
