// Generated from the card store by `just card header`: notes go below the end marker.
//! Mox Tantalite
//! Artifact
//!
//! Suspend 3—{0} (Rather than cast this card from your hand, pay {0} and exile it with three time
//! counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost.)
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 68d2b927fc76, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoxTantalite
    .abilities(&[
        Ability::suspend(3, ManaCost::NONE),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
