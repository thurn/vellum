// Generated from the card store by `just card header`: notes go below the end marker.
//! Repopulate {1}{G}
//! Instant
//!
//! Shuffle all creature cards from target player's graveyard into that player's library.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Repopulate
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&shuffle_into(
                target_player(),
                cards_in(Zone::Graveyard, &target_player(), creature()),
            )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
