// Generated from the card store by `just card header`: notes go below the end marker.
//! Michelangelo, Mutant BFF {2}{G}{G}
//! Legendary Creature — Mutant Ninja Turtle, 4/4
//!
//! Each creature you control with a counter on it can't be blocked by more than one creature.
//! Whenever Michelangelo enters or attacks, create a Mutagen token. (It's an artifact with "{1},
//! {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
// End of the generated card header.
// Provisional (unread 55db4b6844f6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MUTAGEN;
static PAIRED_EFFECT_0: Effect = create_tokens(you(), &MUTAGEN, 1);

pub static CARD: CardDef = Printed::MichelangeloMutantBff
    .abilities(&[
        Ability::rule_change(&blocked_by(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_any_counter(),
            ])),
            BlockedBy::AtMost(1),
        )),
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
    ])
    .card()
    .creating(&[&MUTAGEN]);
