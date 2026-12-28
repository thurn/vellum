// Generated from the card store by `just card header`: notes go below the end marker.
//! Baxter, Fly in the Ointment {3}{U}
//! Legendary Creature — Insect Mutant Scientist, 2/2
//!
//! Whenever Baxter enters or attacks, each creature you control with a counter on it gains flying
//! until end of turn.
//! Whenever you draw a card, put a +1/+1 counter on Baxter.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = modify(
    permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        with_any_counter(),
    ])),
    &[Modification::AddKeywords(Keywords::FLYING)],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::BaxterFlyInTheOintment
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .wordings(&[
        Wording::of(0).says_each().refers(&[(1, Reference::It)]),
        Wording::of(1).says_each(),
    ])
    .card();
