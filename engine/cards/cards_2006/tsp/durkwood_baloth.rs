// Generated from the card store by `just card header`: notes go below the end marker.
//! Durkwood Baloth {4}{G}{G}
//! Creature — Beast, 5/5
//!
//! Suspend 5—{G} (Rather than cast this card from your hand, you may pay {G} and exile it with five
//! time counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread 3993522f0500, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DurkwoodBaloth
    .abilities(&[
        Ability::suspend(5, mana("{G}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
