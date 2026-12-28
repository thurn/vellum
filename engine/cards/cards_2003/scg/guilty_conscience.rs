// Generated from the card store by `just card header`: notes go below the end marker.
//! Guilty Conscience {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature deals damage, this Aura deals that much damage to that creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, Subject};

pub static CARD: CardDef = Printed::GuiltyConscience
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::deals_in_all(Subject::AttachedTo, Dealing::Any)).effect(
            &damage_from(
                this(),
                &Recipients::Permanents(that_card()),
                Amount::Carried,
            ),
        ),
    ])
    .card();
