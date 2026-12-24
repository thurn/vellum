// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Annihilation {2}{R}
//! Instant
//!
//! Fiery Annihilation deals 5 damage to target creature. Exile up to one target Equipment attached
//! to that creature. If that creature would die this turn, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TARGETS: [TargetSpec; 2] = [
    TargetSpec::creature(),
    TargetSpec::up_to_one(TargetKind::Permanent, Filter::Subtype(Subtype::Equipment))
        .attached_to_target(0),
];

pub static CARD: CardDef = Printed::FieryAnnihilation
    .abilities(&[Ability::spell().targeting(&TARGETS).effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        },
        exile(nth_target(1)),
        exile_instead_if_dies_this_turn(target()),
    ]))])
    .card();
