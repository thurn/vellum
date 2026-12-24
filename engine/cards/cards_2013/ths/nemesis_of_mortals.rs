// Generated from the card store by `just card header`: notes go below the end marker.
//! Nemesis of Mortals {4}{G}{G}
//! Creature — Snake, 5/5
//!
//! This spell costs {1} less to cast for each creature card in your graveyard.
//! {7}{G}{G}: Monstrosity 5. This ability costs {1} less to activate for each creature card in your
//! graveyard. (If this creature isn't monstrous, put five +1/+1 counters on it and it becomes
//! monstrous.)
// End of the generated card header.
// Provisional (unread cd6e8974e517, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NemesisOfMortals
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
        Ability::activated(Cost::mana(mana("{7}{G}{G}")))
            .costs_less_by(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )))
            .effect(&monstrosity(5)),
    ])
    .card();
