// Generated from the card store by `just card header`: notes go below the end marker.
//! Outmaneuver {X}{R}
//! Instant
//!
//! X target blocked creatures assign their combat damage this turn as though they weren't blocked.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BLOCKED_AS_UNBLOCKED: RuleChange =
    assigns_combat_damage(target(), Assigns::AlwaysAsThoughUnblocked);

pub static CARD: CardDef = Printed::Outmaneuver
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocked]),
        ))
        .effect(&change_rule(&BLOCKED_AS_UNBLOCKED, Duration::EndOfTurn))])
    .card();
