// Generated from the card store by `just card header`: notes go below the end marker.
//! Zameck Guildmage {G}{U}
//! Creature — Elf Wizard, 2/2
//!
//! {G}{U}: This turn, each creature you control enters with an additional +1/+1 counter on it.
//! {G}{U}, Remove a +1/+1 counter from a creature you control: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZameckGuildmage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}{U}"))).effect(&replace_until(
            &Replacement::others_enter_with_counters(
                &creature_you_control(),
                CounterKind::PlusOne,
                &Amount::Fixed(1),
            ),
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(
            mana("{G}{U}"),
            &[CostPart::remove_counter_from(
                CounterKind::PlusOne,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
