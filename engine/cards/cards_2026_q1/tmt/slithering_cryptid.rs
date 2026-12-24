// Generated from the card store by `just card header`: notes go below the end marker.
//! Slithering Cryptid {2}{G/U}
//! Creature — Fish Mutant, 2/3
//!
//! When this creature enters, create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice
//! this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
// End of the generated card header.
// Provisional (unread 3c7f5cd4e8da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MUTAGEN;

pub static CARD: CardDef = Printed::SlitheringCryptid
    .abilities(&[when_enters(&create_tokens(you(), &MUTAGEN, 1))])
    .card()
    .creating(&[&MUTAGEN]);
