// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazel's Nocturne {3}{B}
//! Instant
//!
//! Return up to two target creature cards from your graveyard to your hand. Each opponent loses 2
//! life and you gain 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HazelsNocturne
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[creature(), yours()]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            lose_life(each_opponent(), 2),
            gain_life(you(), 2),
        ]))])
    .card();
