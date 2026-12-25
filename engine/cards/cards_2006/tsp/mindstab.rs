// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindstab {5}{B}
//! Sorcery
//!
//! Target player discards three cards.
//! Suspend 4—{B} (Rather than cast this card from your hand, you may pay {B} and exile it with four
//! time counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (unread 7c01fe01853e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mindstab
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 3)),
        Ability::suspend(4, mana("{B}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
