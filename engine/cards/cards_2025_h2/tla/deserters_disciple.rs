// Generated from the card store by `just card header`: notes go below the end marker.
//! Deserter's Disciple {1}{R}
//! Creature — Human Rebel Ally, 2/2
//!
//! {T}: Another target creature you control with power 2 or less can't be blocked this turn.
// End of the generated card header.
// Provisional (unread fbe905e611f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertersDisciple
    .abilities(&[Ability::activated(Cost::TAP)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_most(2),
                ]),
            )
            .other(),
        )
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
