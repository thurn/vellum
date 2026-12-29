// Generated from the card store by `just card header`: notes go below the end marker.
//! Screeching Scorchbeast {4}{B}{B}
//! Creature — Bat Mutant, 5/5
//!
//! Flying, menace
//! Whenever this creature attacks, each player gets two rad counters.
//! Whenever one or more nonland cards are milled, you may create that many 2/2 black Zombie Mutant
//! creature tokens. Do this only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE_MUTANT: CardDef = Token::ZombieMutantToken.card();

pub static CARD: CardDef = Printed::ScreechingScorchbeast
    .keywords(Keywords::FLYING.union(Keywords::MENACE))
    .abilities(&[
        whenever_attacks(&add_player_counters(each_player(), CounterKind::Rad, 2)),
        Ability::triggered(&const { Trigger::mills(Players::EachPlayer, nonland(), true) })
            .effect(&may(
                you(),
                &create_tokens_arriving(you(), &ZOMBIE_MUTANT, Amount::Carried, Arrival::NONE),
            ))
            .do_only_once_each_turn(),
    ])
    .card()
    .creating(&[&ZOMBIE_MUTANT]);
