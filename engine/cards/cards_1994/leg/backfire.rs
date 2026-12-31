// Generated from the card store by `just card header`: notes go below the end marker.
//! Backfire {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature deals damage to you, this Aura deals that much damage to that
//! creature's controller.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::Backfire
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &Trigger::deals_damage(Subject::AttachedTo, Dealing::Any, DealtTo::Player)
                .whose(Players::You),
        )
        .effect(&damage_from(
            this(),
            &Recipients::Players(controller_of(that_card())),
            Amount::Carried,
        )),
    ])
    .card();
