// Generated from the card store by `just card header`: notes go below the end marker.
//! Lotus Bloom
//! Artifact
//!
//! Suspend 3—{0} (Rather than cast this card from your hand, pay {0} and exile it with three time
//! counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost.)
//! {T}, Sacrifice this artifact: Add three mana of any one color.
// End of the generated card header.
// Provisional (unread e6377f56be27, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LotusBloom
    .abilities(&[
        Ability::suspend(3, ManaCost::NONE),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::mana(tap_and_sacrifice(), ManaSet::any_color(3)),
    ])
    .card();
