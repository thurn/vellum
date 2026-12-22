// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarulf's Packmate {3}{G}
//! Creature — Wolf, 3/3
//!
//! When this creature enters, draw a card.
//! Foretell {1}{G} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Phase draft eba999bf74d3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarulfsPackmate
    .abilities(&[when_enters(&draw(you(), 1)), Ability::foretell()])
    .casting(&[CastingOption::Foretell(mana("{1}{G}"))])
    .card();
