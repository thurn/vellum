// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Flame's Fury {4}{R}{R}
//! Legendary Planeswalker — Chandra, loyalty 4
//!
//! +1: Chandra deals 2 damage to any target.
//! −2: Chandra deals 4 damage to target creature and 2 damage to that creature's controller.
//! −8: Chandra deals 10 damage to target player and each creature that player controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandraFlamesFury
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(4),
                },
                deal_damage_to(controller_of(target()), 2),
            ])),
        Ability::activated(Cost::loyalty(-8))
            .target(&TargetSpec::player())
            .effect(&Effect::DealDamage {
                to: Recipients::Both(
                    target_player(),
                    cards_in(Zone::Battlefield, &target_player(), creature()),
                ),
                amount: Amount::Fixed(10),
            }),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And])
        .refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
