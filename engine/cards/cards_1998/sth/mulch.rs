// Generated from the card store by `just card header`: notes go below the end marker.
//! Mulch {1}{G}
//! Sorcery
//!
//! Reveal the top four cards of your library. Put all land cards revealed this way into your hand
//! and the rest into your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The four cards revealed.
const THEM: Objects = Objects::RevealedBy(&Players::You);
const LAND: Filter = Filter::Types(Types::LAND);

pub static CARD: CardDef = Printed::Mulch
    .abilities(&[Ability::spell().effect(&sequence(&[
        reveal(top_of_library(&Players::You, 4)),
        return_to_hand(matching(&THEM, LAND)),
        put_into_graveyard(matching(&THEM, Filter::Not(&LAND))),
    ]))])
    .card();
