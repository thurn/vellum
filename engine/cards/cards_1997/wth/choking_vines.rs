// Generated from the card store by `just card header`: notes go below the end marker.
//! Choking Vines {X}{G}
//! Instant
//!
//! Cast this spell only during the declare blockers step.
//! X target attacking creatures become blocked. Choking Vines deals 1 damage to each of those
//! creatures. (This spell works on creatures that can't be blocked.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChokingVines
    .cast_only_if(&during(None, TurnPoint::Step(TurnStep::DeclareBlockers)))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&sequence(&[
            become_blocked(target()),
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
        ]))])
    .card();
