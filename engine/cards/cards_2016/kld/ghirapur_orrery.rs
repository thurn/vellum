// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghirapur Orrery {4}
//! Artifact
//!
//! Each player may play an additional land on each of their turns.
//! At the beginning of each player's upkeep, if that player has no cards in hand, that player draws
//! three cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhirapurOrrery
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::ThatPlayer)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&draw(that_player(), 3)),
    ])
    .card();
