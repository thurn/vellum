// Generated from the card store by `just card header`: notes go below the end marker.
//! Return of the Mole Man {1}{G}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, you may mill two cards.
//! {5}{G}, Sacrifice this enchantment: Create X 1/1 green Minion creature tokens named Moloid,
//! where X is the number of permanent cards in your graveyard. The tokens have "Whenever this token
//! attacks, you may mill a card." Activate only as a sorcery.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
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

pub static CARD: CardDef = Printed::ReturnOfTheMoleMan
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&may(you(), &mill(you(), 2))),
        Ability::activated(Cost::of(mana("{5}{G}"), &[CostPart::SACRIFICE]))
            .effect(&create_tokens_arriving(
                you(),
                &MOLOID,
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::PERMANENT),
                )),
                Arrival::NONE,
            ))
            .as_a_sorcery(),
    ])
    .card()
    .creating(&[&MOLOID]);
