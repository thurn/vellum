// Generated from the card store by `just card header`: notes go below the end marker.
//! Destructive Urge {1}{R}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature deals combat damage to a player, that player sacrifices a land of
//! their choice.
// End of the generated card header.
// Provisional (unread 4c9ff103fcfc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::DestructiveUrge
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sacrifice_chosen(
            that_player(),
            Filter::Types(Types::LAND),
            1,
        )),
    ])
    .card();
