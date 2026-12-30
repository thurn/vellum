// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault 12: The Necropolis {4}{B}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Each player gets three rad counters.
//! II — Create X 2/2 black Zombie Mutant creature tokens, where X is the total number of rad
//! counters among players.
//! III — Put two +1/+1 counters on each creature you control that's a Zombie or Mutant.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE_MUTANT: CardDef = Token::ZombieMutantToken.card();

pub static CARD: CardDef = Printed::Vault12TheNecropolis
    .abilities(&[
        Ability::chapter(1).effect(&add_player_counters(each_player(), CounterKind::Rad, 3)),
        Ability::chapter(2).effect(&create_tokens_arriving(
            you(),
            &ZOMBIE_MUTANT,
            Amount::PlayerCounters(Players::EachPlayer, CounterKind::Rad),
            Arrival::NONE,
        )),
        Ability::chapter(3).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Subtype(Subtype::Mutant),
                ]),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            2,
        )),
    ])
    .card()
    .creating(&[&ZOMBIE_MUTANT]);
