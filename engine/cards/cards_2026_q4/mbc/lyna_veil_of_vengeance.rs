// Generated from the card store by `just card header`: notes go below the end marker.
//! Lyna, Veil of Vengeance {W}{U}{B}
//! Legendary Creature — Soltari Cleric, 2/3
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Whenever a creature you control with shadow deals combat damage to a player, draw a card.
//! {3}: Put a shadow counter on another target creature. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 1c82ab227da8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::LynaVeilOfVengeance
    .keywords(Keywords::SHADOW)
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::SHADOW),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::mana(mana("{3}")))
            .as_a_sorcery()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&add_counters(target(), CounterKind::Shadow, 1)),
    ])
    .card();
