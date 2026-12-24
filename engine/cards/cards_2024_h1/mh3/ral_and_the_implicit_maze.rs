// Generated from the card store by `just card header`: notes go below the end marker.
//! Ral and the Implicit Maze {3}{R}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — This Saga deals 2 damage to each creature and planeswalker your opponents control.
//! II — You may discard a card. If you do, exile the top two cards of your library. You may play
//! them until the end of your next turn.
//! III — Create a Spellgorger Weird token. (It's a {2}{R} 2/2 Weird creature with "Whenever you
//! cast a noncreature spell, put a +1/+1 counter on Spellgorger Weird.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static SPELLGORGER: CardDef = Token::SpellgorgerWeird
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .named_only()
    .card();

pub static CARD: CardDef = Printed::RalAndTheImplicitMaze
    .abilities(&[
        Ability::chapter(1).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                Filter::Whose(&Players::EachOpponent),
            ]))),
            amount: Amount::Fixed(2),
        }),
        Ability::chapter(2).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(
                if_you_do(),
                &sequence(&[
                    exile(top_of_library(&you(), 2)),
                    permit_cast(
                        you(),
                        those(),
                        Duration::EndOfYourNextTurn,
                        CastTerms::PLAIN.played(),
                    ),
                ]),
            ),
        ])),
        Ability::chapter(3).effect(&create_tokens(you(), &SPELLGORGER, 1)),
    ])
    .card()
    .creating(&[&SPELLGORGER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
