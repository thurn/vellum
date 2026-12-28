// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavern-Hoard Dragon {7}{R}{R}
//! Creature — Dragon, 6/6
//!
//! This spell costs {X} less to cast, where X is the greatest number of artifacts an opponent
//! controls.
//! Flying, trample, haste
//! Whenever this creature deals combat damage to a player, you create a Treasure token for each
//! artifact that player controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "The greatest number of artifacts an opponent controls."
const MOST_ARTIFACTS: Amount = Amount::Most(
    Players::EachOpponent,
    &Amount::Count(&permanents_controlled_by(
        &Players::You,
        Filter::Types(Types::ARTIFACT),
    )),
);

pub static CARD: CardDef = Printed::CavernHoardDragon
    .keywords(
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&MOST_ARTIFACTS)).on_the_stack(),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &create_tokens_arriving(
                you(),
                &TREASURE,
                Amount::Count(&permanents_controlled_by(
                    &Players::ThatPlayer,
                    Filter::Types(Types::ARTIFACT),
                )),
                Arrival::NONE,
            ),
        ),
    ])
    .wordings(&[Wording::of(1).says_you()])
    .card()
    .creating(&[&TREASURE]);
