// Generated from the card store by `just card header`: notes go below the end marker.
//! Ragged Playmate {1}{R}
//! Artifact Creature — Toy, 2/2
//!
//! {1}, {T}: Target creature with power 2 or less can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 0a8c946ea6fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaggedPlaymate
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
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
            ))],
    )
    .card();
