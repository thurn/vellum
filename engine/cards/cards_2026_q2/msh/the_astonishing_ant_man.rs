// Generated from the card store by `just card header`: notes go below the end marker.
//! The Astonishing Ant-Man {G}{U}
//! Legendary Creature — Human Scientist Hero, 1/1
//!
//! Whenever you draw a card, put a +1/+1 counter on The Astonishing Ant-Man.
//! {2}{G}, {T}, Remove any number of +1/+1 counters from The Astonishing Ant-Man: Create that many
//! 1/1 green Insect creature tokens.
// End of the generated card header.
// Provisional (unread 5bb6c84b844f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Astonishing Ant-Man
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::TheAstonishingAntMan
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{2}{G}"),
            &[
                CostPart::TAP,
                CostPart::remove_any_number(CounterKind::PlusOne),
            ],
        ))
        .effect(&create_tokens_arriving(
            you(),
            &INSECT,
            Amount::Paid(PaidAmount::CountersPaid),
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&INSECT]);
