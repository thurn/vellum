// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghastly Conscription {5}{B}{B}
//! Sorcery
//!
//! Exile all creature cards from target player's graveyard in a face-down pile, shuffle that pile,
//! then manifest those cards. (To manifest a card, put it onto the battlefield face down as a 2/2
//! creature. Turn it face up any time for its mana cost if it's a creature card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhastlyConscription
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::ManifestShuffled(cards_in(
                Zone::Graveyard,
                &target_player(),
                creature(),
            )),
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
