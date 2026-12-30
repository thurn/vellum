// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Rock Sled {1}{R}
//! Creature — Goblin, 3/1
//!
//! Trample
//! This creature doesn't untap during your untap step if it attacked during your last turn.
//! This creature can't attack unless defending player controls a Mountain.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinRockSled
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Is(
            Objects::This,
            Filter::AttackedDuringYourLastTurn,
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&permanents_controlled_by(
                &Players::DefendingPlayer,
                Filter::Subtype(Subtype::Mountain),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
