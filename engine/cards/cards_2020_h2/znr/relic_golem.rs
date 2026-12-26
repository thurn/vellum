// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic Golem {3}
//! Artifact Creature — Golem, 6/6
//!
//! This creature can't attack or block unless an opponent has eight or more cards in their
//! graveyard.
//! {2}, {T}: Target player mills two cards. (They put the top two cards of their library into their
//! graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelicGolem
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::Count(&graveyard_of(&Players::You)),
            ),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ))),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 2)),
    ])
    .card();
