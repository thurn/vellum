// Generated from the card store by `just card header`: notes go below the end marker.
//! Michelangelo, Weirdness to 11 {1}{G}
//! Legendary Creature — Mutant Ninja Turtle, 1/1
//!
//! When Michelangelo enters, create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice
//! this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
//! If one or more +1/+1 counters would be put on a creature you control, that many plus one +1/+1
//! counters are put on it instead.
// End of the generated card header.
// Provisional (unread 4522aee70eff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MUTAGEN;

pub static CARD: CardDef = Printed::MichelangeloWeirdnessTo11
    .abilities(&[
        when_enters(&create_tokens(you(), &MUTAGEN, 1)),
        Ability::replacing(&Replacement::counters_put(
            &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Plus(1),
        )),
    ])
    .card()
    .creating(&[&MUTAGEN]);
