// Generated from the card store by `just card header`: notes go below the end marker.
//! Sam, Loyal Attendant {1}{G}{W}
//! Legendary Creature — Halfling Peasant, 2/4
//!
//! Partner with Frodo, Adventurous Hobbit (When this creature enters, target player may put Frodo
//! into their hand from their library, then shuffle.)
//! At the beginning of combat on your turn, create a Food token. (It's an artifact with "{2}, {T},
//! Sacrifice this token: You gain 3 life.")
//! Activated abilities of Foods you control cost {1} less to activate.
// End of the generated card header.
// Provisional (unread b7081ed13c09, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::SamLoyalAttendant
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Frodo, Adventurous Hobbit")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Frodo, Adventurous Hobbit"),
        )),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&create_tokens(you(), &FOOD, 1)),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::Matching(Filter::All(&[
                    Filter::Subtype(Subtype::Food),
                    Filter::Whose(&Players::You),
                ])),
                mana_abilities: true,
                less: 1,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Any,
                targeting: None,
            },
        )),
    ])
    .card()
    .creating(&[&FOOD]);
