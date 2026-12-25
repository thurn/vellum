// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroes Remembered {6}{W}{W}{W}
//! Sorcery
//!
//! You gain 20 life.
//! Suspend 10—{W} (Rather than cast this card from your hand, you may pay {W} and exile it with ten
//! time counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (unread 06634fff8c34, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeroesRemembered
    .abilities(&[
        Ability::spell().effect(&gain_life(you(), 20)),
        Ability::suspend(10, mana("{W}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
