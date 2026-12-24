// Generated from the card store by `just card header`: notes go below the end marker.
//! Memory Worm {1}{R}
//! Creature — Alien Worm, 1/1
//!
//! Paradox — Whenever you cast a spell from anywhere other than your hand, this creature deals 2
//! damage to target player. That player discards a card, then draws a card. Put a +1/+1 counter on
//! this creature.
// End of the generated card header.
// Provisional (unread e757b8ae6aac, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemoryWorm
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_outside_hand(Players::You, Filter::Any) },
    )
    .joined(&[vellum_card::Join::Stop, vellum_card::Join::Then])
    .target(&TargetSpec::player())
    .effect(&sequence(&[
        deal_damage_to(target_player(), 2),
        discard(target_player(), 1),
        draw(target_player(), 1),
        add_counters(this(), CounterKind::PlusOne, 1),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Paradox")])
    .card();
