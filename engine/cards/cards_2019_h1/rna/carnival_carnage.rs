// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnival {B/R}
//! Instant
//!
//! Carnival deals 1 damage to target creature or planeswalker and 1 damage to that permanent's
//! controller.
//!
//! Carnage {2}{B}{R}
//! Sorcery
//!
//! Carnage deals 3 damage to target opponent. That player discards two cards.
// End of the generated card header.
// Provisional (unread fb55f3eac4ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::CarnivalCarnage,
    PrintedShape::Carnival,
    &[
        Printed::Carnival.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&deal_damage_to_target_and_its_controller::<1, 1>())]),
        Printed::Carnage.abilities(&[Ability::spell().target(&TargetSpec::opponent()).effect(
            &sequence(&[
                deal_damage_to(target_player(), 3),
                discard(target_player(), 2),
            ]),
        )]),
    ],
);
