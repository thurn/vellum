// Generated from the card store by `just card header`: notes go below the end marker.
//! Sol Talisman
//! Artifact
//!
//! Suspend 3—{1} (Rather than cast this card from your hand, pay {1} and exile it with three time
//! counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost.)
//! {T}: Add {C}{C}.
// End of the generated card header.
// Provisional (unread 978cb6895fac, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolTalisman
    .abilities(&[
        Ability::suspend(3, mana("{1}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)),
    ])
    .card();
