// Generated from the card store by `just card header`: notes go below the end marker.
//! Molderhulk {7}{B}{G}
//! Creature — Fungus Zombie, 6/6
//!
//! Undergrowth — This spell costs {1} less to cast for each creature card in your graveyard.
//! When this creature enters, return target land card from your graveyard to the battlefield.
// End of the generated card header.
// Phase draft fcc4c1791ce8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Molderhulk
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
        .on_the_stack()
        .undergrowth(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .card();
