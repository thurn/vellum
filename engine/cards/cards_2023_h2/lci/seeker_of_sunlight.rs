// Generated from the card store by `just card header`: notes go below the end marker.
//! Seeker of Sunlight {G}
//! Creature — Merfolk Scout, 1/1
//!
//! {2}{G}: This creature explores. Activate only as a sorcery. (Reveal the top card of your
//! library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this
//! creature, then put the card back or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 079cfd49e4b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeekerOfSunlight
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}")))
        .as_a_sorcery()
        .effect(&explore(this()))])
    .card();
