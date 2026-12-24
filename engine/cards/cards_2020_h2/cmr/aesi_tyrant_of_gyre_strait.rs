// Generated from the card store by `just card header`: notes go below the end marker.
//! Aesi, Tyrant of Gyre Strait {4}{G}{U}
//! Legendary Creature — Serpent, 5/5
//!
//! You may play an additional land on each of your turns.
//! Landfall — Whenever a land you control enters, you may draw a card.
// End of the generated card header.
// Phase draft 547848664ee6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AesiTyrantOfGyreStrait
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
