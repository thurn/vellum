// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle for Bretagard {1}{G}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create a 1/1 white Human Warrior creature token.
//! II — Create a 1/1 green Elf Warrior creature token.
//! III — Choose any number of artifact tokens and/or creature tokens you control with different
//! names. For each of them, create a token that's a copy of it.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMAN_WARRIOR: CardDef = Token::HumanWarriorToken.card();
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

const TOKENS: Objects = permanents(Filter::All(&[
    Filter::Token,
    Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ]),
    yours(),
]));

pub static CARD: CardDef = Printed::BattleForBretagard
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &HUMAN_WARRIOR, 1)),
        Ability::chapter(2).effect(&create_tokens(you(), &ELF_WARRIOR, 1)),
        Ability::chapter(3).effect(&sequence(&[
            choose_different_names(you(), TOKENS, Prompt::new(Purpose::Choose)),
            create_copies_arriving(you(), those(), Amount::Fixed(1), None, &Arrival::NONE),
        ])),
    ])
    .card()
    .creating(&[&HUMAN_WARRIOR, &ELF_WARRIOR]);
