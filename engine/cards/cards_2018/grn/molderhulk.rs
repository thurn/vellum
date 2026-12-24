// Generated from the card store by `just card header`: notes go below the end marker.
//! Molderhulk {7}{B}{G}
//! Creature — Fungus Zombie, 6/6
//!
//! Undergrowth — This spell costs {1} less to cast for each creature card in your graveyard.
//! When this creature enters, return target land card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread fcc4c1791ce8, rulings, ui): `just set debt` says what is left to settle.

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
