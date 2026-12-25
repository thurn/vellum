// Generated from the card store by `just card header`: notes go below the end marker.
//! Endless Scream {X}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! This Aura enters with X scream counters on it.
//! Enchanted creature gets +1/+0 for each scream counter on this Aura.
// End of the generated card header.
// Provisional (unread 2d4ab6601801, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EndlessScream
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Scream,
            &Amount::X,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Scream),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
