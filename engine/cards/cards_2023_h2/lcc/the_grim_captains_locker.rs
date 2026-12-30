// Generated from the card store by `just card header`: notes go below the end marker.
//! The Grim Captain's Locker {3}{B}
//! Legendary Artifact
//!
//! {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
//! {T}: Until end of turn, each creature card in your graveyard gains "Escape—{3}{B}, Exile four
//! other cards from your graveyard." (You may cast a card with escape from your graveyard for its
//! escape cost.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheGrimCaptainsLocker
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&surveil(you(), 1)),
        Ability::activated(Cost::TAP).effect(&modify(
            cards_in(Zone::Graveyard, &Players::You, creature()),
            &[Modification::GrantEscapeAt {
                mana: mana("{3}{B}"),
                exile: 4,
            }],
            Duration::EndOfTurn,
        )),
    ])
    .card();
