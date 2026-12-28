// Generated from the card store by `just card header`: notes go below the end marker.
//! Ka-Zar of the Savage Land {4}{G}
//! Legendary Creature — Human Barbarian Hero, 3/2
//!
//! You may look at the top card of your library any time.
//! You may play lands from the top of your library.
//! When Ka-Zar enters, create Zabu, a legendary 2/2 green Cat creature token with "Landfall —
//! Whenever a land you control enters, put a +1/+1 counter on Zabu."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Zabu: "Landfall — Whenever a land you control enters, put a +1/+1 counter on Zabu."
static ZABU: CardDef = Token::Zabu
    .abilities(&[Ability::triggered(&Trigger::of(
        vellum_card::TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ])),
    ))
    .landfall()
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();

pub static CARD: CardDef = Printed::KaZarOfTheSavageLand
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Library),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::ENTERS).effect(&create_tokens(you(), &ZABU, 1)),
    ])
    .card()
    .creating(&[&ZABU]);
