// Generated from the card store by `just card header`: notes go below the end marker.
//! Minotaur Explorer {1}{R}
//! Creature — Minotaur Scout, 3/3
//!
//! When this creature enters, sacrifice it unless you discard a card at random.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinotaurExplorer
    .abilities(&[when_enters(&sequence(&[
        may(you(), &discard_at_random(you(), Amount::Fixed(1))),
        if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
