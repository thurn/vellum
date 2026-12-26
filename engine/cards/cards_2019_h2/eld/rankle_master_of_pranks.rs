// Generated from the card store by `just card header`: notes go below the end marker.
//! Rankle, Master of Pranks {2}{B}{B}
//! Legendary Creature — Faerie Rogue, 3/3
//!
//! Flying, haste
//! Whenever Rankle deals combat damage to a player, choose any number —
//! • Each player discards a card.
//! • Each player loses 1 life and draws a card.
//! • Each player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PRANKS: Modal = Modal::choose(
    ModeCount::up_to(&Amount::Fixed(3), 3),
    &[
        Mode::new(&discard(each_player(), 1), &[]),
        Mode::new(
            &sequence(&[lose_life(each_player(), 1), draw(each_player(), 1)]),
            &[],
        ),
        Mode::new(&sacrifice_chosen(each_player(), creature(), 1), &[]),
    ],
);

pub static CARD: CardDef = Printed::RankleMasterOfPranks
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).choosing(&PRANKS)])
    .card();
