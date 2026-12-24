// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Nomad {2}{R}
//! Creature — Dwarf Nomad, 1/1
//!
//! {T}: Target creature with power 2 or less can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 63a77dddf4ac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenNomad
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
        ))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
