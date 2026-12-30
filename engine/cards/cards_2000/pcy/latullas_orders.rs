// Generated from the card store by `just card header`: notes go below the end marker.
//! Latulla's Orders {1}{R}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Whenever enchanted creature deals combat damage to defending player, you may destroy target
//! artifact that player controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::LatullasOrders
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT))
                .that_player_controls(),
        )
        .effect(&may(you(), &destroy(target()))),
    ])
    .card();
