// Generated from the card store by `just card header`: notes go below the end marker.
//! Glissa Sunslayer {1}{B}{G}
//! Legendary Creature — Phyrexian Zombie Elf, 3/3
//!
//! First strike, deathtouch
//! Whenever Glissa Sunslayer deals combat damage to a player, choose one —
//! • You draw a card and lose 1 life.
//! • Destroy target enchantment.
//! • Remove up to three counters from target permanent.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlissaSunslayer
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FIRST_STRIKE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).choosing(&Modal::choose_one(
            &[
                Mode::new(&sequence(&[draw(you(), 1), lose_life(you(), 1)]), &[]),
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
                ),
                Mode::new(
                    &remove_up_to_counters(target(), None, 3),
                    &[TargetSpec::permanent(Filter::Any)],
                ),
            ],
        )),
    ])
    .card();
