// Generated from the card store by `just card header`: notes go below the end marker.
//! Flourishing Defenses {4}{G}
//! Enchantment
//!
//! Whenever a -1/-1 counter is put on a creature, you may create a 1/1 green Elf Warrior creature
//! token.
// End of the generated card header.
// Phase draft 4e72f4f5d757: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Flourishing Defenses
static ELF_WARRIOR: CardDef = Token::ElfWarriorTokenG.card();

pub static CARD: CardDef = Printed::FlourishingDefenses
    .abilities(&[Ability::triggered(
        &const {
            Trigger::counters_put(
                Some(CounterKind::MinusOne),
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&may(you(), &create_tokens(you(), &ELF_WARRIOR, 1)))])
    .card()
    .creating(&[&ELF_WARRIOR]);
