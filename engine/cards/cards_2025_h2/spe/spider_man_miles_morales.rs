// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Man, Miles Morales {4}{G}{G}
//! Legendary Creature — Spider Human Hero, 5/5
//!
//! Vigilance, trample (Attacking doesn't cause this creature to tap. He can deal excess combat
//! damage to the player he's attacking.)
//! Whenever Spider-Man enters or attacks, put a +1/+1 counter on each other creature you control.
//! Those creatures gain trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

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
    modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        &[Modification::AddKeywords(Keywords::TRAMPLE)],
        Duration::EndOfTurn,
    ),
]);

pub static CARD: CardDef = Printed::SpiderManMilesMorales
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
