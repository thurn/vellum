// Generated from the card store by `just card header`: notes go below the end marker.
//! Rift Bolt {2}{R}
//! Sorcery
//!
//! Rift Bolt deals 3 damage to any target.
//! Suspend 1—{R} (Rather than cast this card from your hand, you may pay {R} and exile it with a
//! time counter on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (unread f0985db4a4e6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiftBolt
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
        Ability::suspend(1, mana("{R}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
