// Generated from the card store by `just card header`: notes go below the end marker.
//! Vantress Gargoyle {1}{U}
//! Artifact Creature — Gargoyle, 5/4
//!
//! Flying
//! This creature can't attack unless defending player has seven or more cards in their graveyard.
//! This creature can't block unless you have four or more cards in hand.
//! {T}: Each player mills a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VantressGargoyle
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&graveyard_of(&Players::DefendingPlayer)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        ))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))),
        Ability::activated(Cost::TAP).effect(&mill(each_player(), 1)),
    ])
    .card();
