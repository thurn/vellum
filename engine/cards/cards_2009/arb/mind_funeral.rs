// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Funeral {1}{U}{B}
//! Sorcery
//!
//! Target opponent reveals cards from the top of their library until four land cards are revealed.
//! That player puts all cards revealed this way into their graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindFuneral
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&reveal_until_then(
            target_player(),
            land(),
            &Revealed::new(PutTo::Graveyard, LibraryRest::Graveyard).matching(4),
        ))])
    .card();
