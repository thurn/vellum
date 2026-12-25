// Generated from the card store by `just card header`: notes go below the end marker.
//! Petrified Plating {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2.
//! Suspend 2—{G} (Rather than cast this card from your hand, you may pay {G} and exile it with two
//! time counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (unread 417b6b79cde8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PetrifiedPlating
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::suspend(2, mana("{G}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
