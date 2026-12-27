// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestral Vision
//! Sorcery
//!
//! Suspend 4—{U} (Rather than cast this card from your hand, pay {U} and exile it with four time
//! counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost.)
//! Target player draws three cards.
// End of the generated card header.
// Provisional (unread 584fd81c841e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncestralVision
    .abilities(&[
        Ability::suspend(4, mana("{U}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&draw(target_player(), 3)),
    ])
    .card();
