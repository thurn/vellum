// Generated from the card store by `just card header`: notes go below the end marker.
//! Cult Guildmage {B}{R}
//! Creature — Human Shaman, 2/2
//!
//! {3}{B}, {T}: Target player discards a card. Activate only as a sorcery.
//! {R}, {T}: This creature deals 1 damage to target opponent or planeswalker.
// End of the generated card header.
// Provisional (unread fd5625fcdb64, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CultGuildmage
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{B}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
