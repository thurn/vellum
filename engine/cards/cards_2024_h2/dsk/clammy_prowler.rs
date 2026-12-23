// Generated from the card store by `just card header`: notes go below the end marker.
//! Clammy Prowler {3}{U}
//! Enchantment Creature — Horror, 2/5
//!
//! Whenever this creature attacks, another target attacking creature can't be blocked this turn.
// End of the generated card header.
// Phase draft 5741dc310475: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClammyProwler
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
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
