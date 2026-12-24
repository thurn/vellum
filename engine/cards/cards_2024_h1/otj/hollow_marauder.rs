// Generated from the card store by `just card header`: notes go below the end marker.
//! Hollow Marauder {6}{B}
//! Creature — Specter Rogue, 4/2
//!
//! This spell costs {1} less to cast for each creature card in your graveyard.
//! Flying
//! When this creature enters, any number of target opponents each discard a card. For each of those
//! opponents who didn't discard a card with mana value 4 or greater, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The targeted opponents, less those who discarded a card with mana value 4 or greater: each
/// discards one card, so each such card stands for one of them.
const DRAWS: Amount = Amount::Difference(
    &Amount::PlayersWho(target_player(), &Condition::All(&[])),
    &Amount::Count(&Objects::Matching(&Objects::Those, mana_value_at_least(4))),
);

pub static CARD: CardDef = Printed::HollowMarauder
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            ))),
        ))
        .on_the_stack(),
        when_enters(&sequence(&[
            discard(target_player(), 1),
            Effect::Draw {
                player: you(),
                count: DRAWS,
            },
        ]))
        .target(&TargetSpec::opponent().range(0, u8::MAX)),
    ])
    .card();
