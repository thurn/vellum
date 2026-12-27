// Generated from the card store by `just card header`: notes go below the end marker.
//! Coax from the Blind Eternities {2}{U}
//! Sorcery
//!
//! You may reveal an Eldrazi card you own from outside the game or choose a face-up Eldrazi card
//! you own in exile. Put that card into your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoaxFromTheBlindEternities
    .abilities(
        &[Ability::spell().effect(&Effect::Bring(Bring::WishOrExile {
            filter: Filter::Subtype(Subtype::Eldrazi),
        }))],
    )
    .card();
