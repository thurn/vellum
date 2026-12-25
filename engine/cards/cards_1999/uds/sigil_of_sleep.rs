// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigil of Sleep {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature deals damage to a player, return target creature that player
//! controls to its owner's hand.
// End of the generated card header.
// Provisional (unread c13ee7a05b89, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SigilOfSleep
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Any,
            DealtTo::Player,
        ))
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&return_to_hand(target())),
    ])
    .card();
