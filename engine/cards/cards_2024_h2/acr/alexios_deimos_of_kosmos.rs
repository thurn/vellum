// Generated from the card store by `just card header`: notes go below the end marker.
//! Alexios, Deimos of Kosmos {3}{R}
//! Legendary Creature — Human Berserker, 4/4
//!
//! Trample
//! Alexios attacks each combat if able, can't be sacrificed, and can't attack its owner.
//! At the beginning of each player's upkeep, that player gains control of Alexios, untaps it, and
//! puts a +1/+1 counter on it. It gains haste until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlexiosDeimosOfKosmos
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::rule_change(&CANT_BE_SACRIFICED).in_paragraph_before(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackItsOwner(Objects::This),
            when: When::Never,
        })
        .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                modify(
                    this(),
                    &[Modification::ControlBy(&that_player())],
                    Duration::Indefinite,
                ),
                Effect::Untap(this()),
                add_counters(this(), CounterKind::PlusOne, 1),
                modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
