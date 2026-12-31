// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning Sun's Avatar {3}{R}{R}{R}
//! Creature — Dinosaur Avatar, 6/6
//!
//! When this creature enters, it deals 3 damage to target opponent or planeswalker and 3 damage to
//! up to one target creature.
// End of the generated card header.
// Provisional (unread 88098b8d70da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BurningSunsAvatar
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .targeting(&[
            TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            ),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
        ])
        .effect(&Effect::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::target(SpecIx::new(0)), Amount::Fixed(3)),
                (Recipients::Permanents(nth_target(1)), Amount::Fixed(3)),
            ],
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
