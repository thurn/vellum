// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnhart Rejuvenator {3}{G}
//! Creature — Human Warlock, 2/4
//!
//! When this creature enters, you gain 3 life.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft e433f34d7c44: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnhartRejuvenator
    .abilities(&[
        when_enters(&gain_life(you(), 3)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
