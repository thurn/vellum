// Generated from the card store by `just card header`: notes go below the end marker.
//! Rift Sower {2}{G}
//! Creature — Elf Druid, 1/3
//!
//! {T}: Add one mana of any color.
//! Suspend 2—{G} (Rather than cast this card from your hand, you may pay {G} and exile it with two
//! time counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (unread d409c686165b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiftSower
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::suspend(2, mana("{G}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
