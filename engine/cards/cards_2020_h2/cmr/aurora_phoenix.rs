// Generated from the card store by `just card header`: notes go below the end marker.
//! Aurora Phoenix {4}{R}{R}
//! Creature — Phoenix, 5/3
//!
//! Flying
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! Whenever you cast a spell with cascade, return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever you cast a spell with cascade".
const CASCADE_CAST: Trigger = Trigger::casts(Players::You, Filter::HasCascade);

pub static CARD: CardDef = Printed::AuroraPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::cascade(),
        Ability::triggered(&CASCADE_CAST)
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();
