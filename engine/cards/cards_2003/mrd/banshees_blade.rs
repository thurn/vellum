// Generated from the card store by `just card header`: notes go below the end marker.
//! Banshee's Blade {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 for each charge counter on this Equipment.
//! Whenever equipped creature deals combat damage, put a charge counter on this Equipment.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 8a5455b16c1f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::BansheesBlade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Charge),
                &Amount::Counters(Objects::This, CounterKind::Charge),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Anything,
        ))
        .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::equip(mana("{2}")),
    ])
    .card();
