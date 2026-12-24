// Generated from the card store by `just card header`: notes go below the end marker.
//! Alabaster Dragon {4}{W}{W}
//! Creature — Dragon, 4/4
//!
//! Flying
//! When this creature dies, shuffle it into its owner's library.
// End of the generated card header.
// Provisional (unread 49357e118f28, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlabasterDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&shuffle_into(
        Players::OwnerOf(that_card_from_your_graveyard()),
        that_card_from_your_graveyard(),
    ))])
    .card();
