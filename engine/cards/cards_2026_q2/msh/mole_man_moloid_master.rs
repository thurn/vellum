// Generated from the card store by `just card header`: notes go below the end marker.
//! Mole Man, Moloid Master {2}{G}
//! Legendary Creature — Human Villain, 1/1
//!
//! You may play lands from your graveyard.
//! Landfall — Whenever a land you control enters, create a 1/1 green Minion creature token named
//! Moloid with "Whenever this token attacks, you may mill a card."
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mole Man, Moloid Master
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static MOLOID: CardDef = Token::Moloid
    .abilities(&[whenever_attacks(&may(you(), &mill(you(), 1)))])
    .card();

pub static CARD: CardDef = Printed::MoleManMoloidMaster
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Graveyard),
            when: When::AsUsual,
        }),
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&create_tokens(you(), &MOLOID, 1)),
    ])
    .card()
    .creating(&[&MOLOID]);
