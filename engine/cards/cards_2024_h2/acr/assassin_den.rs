// Generated from the card store by `just card header`: notes go below the end marker.
//! Assassin Den {3}{U}
//! Creature — Wall, 2/4
//!
//! Defender (This creature can't attack.)
//! {3}{U}: Put a +1/+1 counter on target creature you control. It can't be blocked this turn.
//! Activate only as a sorcery.
// End of the generated card header.
// Phase draft be499a27cd5a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssassinDen
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}")))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
