// Generated from the card store by `just card header`: notes go below the end marker.
//! Necromantic Thirst {2}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature deals combat damage to a player, you may return target creature card
//! from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 3683d48e6e91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::NecromanticThirst
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&may(you(), &return_to_hand(target()))),
    ])
    .card();
