// Generated from the card store by `just card header`: notes go below the end marker.
//! Aragorn and Arwen, Wed {4}{G}{W}
//! Legendary Creature — Human Elf Noble, 3/6
//!
//! Vigilance
//! Whenever Aragorn and Arwen enters or attacks, put a +1/+1 counter on each other creature you
//! control. You gain 1 life for each other creature you control.
// End of the generated card header.
// Phase draft e9b4ac07212e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = sequence(&[
    add_counters(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        CounterKind::PlusOne,
        1,
    ),
    Effect::GainLife {
        player: you(),
        amount: Amount::Count(&Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))),
    },
]);

pub static CARD: CardDef = Printed::AragornAndArwenWed
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
    ])
    .card();
