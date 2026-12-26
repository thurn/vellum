// Generated from the card store by `just card header`: notes go below the end marker.
//! Rashmi, Eternities Crafter {2}{G}{U}
//! Legendary Creature — Elf Druid, 2/3
//!
//! Whenever you cast your first spell each turn, reveal the top card of your library. You may cast
//! it without paying its mana cost if it's a spell with lesser mana value. If you don't cast it,
//! put it into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RashmiEternitiesCrafter
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(1)),
    )
    .effect(&dig_looking(
        you(),
        Amount::Fixed(1),
        Taken::RevealMayCastBelowOrHand(&Amount::ManaValue(Objects::TriggeredOn)),
        LibraryRest::Hand,
    ))])
    .card();
