// Generated from the card store by `just card header`: notes go below the end marker.
//! Shinra Reinforcements {2}{B}
//! Creature — Human Soldier, 2/3
//!
//! When this creature enters, mill three cards and you gain 3 life. (To mill three cards, put the
//! top three cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShinraReinforcements
    .abilities(&[when_enters(&sequence(&[
        mill(you(), 3),
        gain_life(you(), 3),
    ]))])
    .card();
