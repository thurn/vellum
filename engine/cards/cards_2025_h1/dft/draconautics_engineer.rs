// Generated from the card store by `just card header`: notes go below the end marker.
//! Draconautics Engineer {1}{R}
//! Creature — Goblin Artificer, 2/2
//!
//! Exhaust — {R}: Other creatures you control gain haste until end of turn. Put a +1/+1 counter on
//! this creature. (Activate each exhaust ability only once.)
//! Exhaust — {3}{R}: Create a 4/4 red Dinosaur Dragon creature token with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Draconautics Engineer
static DINOSAUR_DRAGON: CardDef = Token::DinosaurDragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DraconauticsEngineer
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}")))
            .exhaust()
            .effect(&sequence(&[
                modify(
                    Objects::Other(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]))),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
        Ability::activated(Cost::mana(mana("{3}{R}")))
            .exhaust()
            .effect(&create_tokens(you(), &DINOSAUR_DRAGON, 1)),
    ])
    .card()
    .creating(&[&DINOSAUR_DRAGON]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
