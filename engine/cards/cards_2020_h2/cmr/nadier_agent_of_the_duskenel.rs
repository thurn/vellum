// Generated from the card store by `just card header`: notes go below the end marker.
//! Nadier, Agent of the Duskenel {5}{B}
//! Legendary Creature — Elf Warrior, 3/3
//!
//! Whenever a token you control leaves the battlefield, put a +1/+1 counter on Nadier.
//! When Nadier leaves the battlefield, create a number of 1/1 green Elf Warrior creature tokens
//! equal to its power.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread c2e4708d9b37, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nadier, Agent of the Duskenel
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Leaves,
    vellum_card::Subject::A(Filter::All(&[Filter::Whose(&Players::You), Filter::Token])),
);
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::NadierAgentOfTheDuskenel
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::LEAVES).effect(&create_tokens_arriving(
            you(),
            &ELF_WARRIOR,
            Amount::Power(Objects::This),
            Arrival::NONE,
        )),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card()
    .creating(&[&ELF_WARRIOR]);
