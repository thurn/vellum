// Generated from the card store by `just card header`: notes go below the end marker.
//! Consuming Sinkhole {3}{R}
//! Instant
//!
//! Devoid (This card has no color.)
//! Choose one —
//! • Exile target land creature.
//! • Consuming Sinkhole deals 4 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread 709fa29b0309, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsumingSinkhole
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &exile(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Types(Types::CREATURE)]),
            )],
        ),
        Mode::new(
            &deal_damage_to_any_target(4),
            &[TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            )],
        ),
    ]))])
    .card();
