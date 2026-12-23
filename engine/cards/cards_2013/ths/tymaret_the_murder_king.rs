// Generated from the card store by `just card header`: notes go below the end marker.
//! Tymaret, the Murder King {B}{R}
//! Legendary Creature — Zombie Warrior, 2/2
//!
//! {1}{R}, Sacrifice another creature: Tymaret deals 2 damage to target player or planeswalker.
//! {1}{B}, Sacrifice a creature: Return this card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 111912cbbb9d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TymaretTheMurderKing
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(2)),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .in_graveyard()
        .effect(&return_to_hand(this())),
    ])
    .card();
