// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa, Voice of Zendikar {1}{G}{G}
//! Legendary Planeswalker — Nissa, loyalty 3
//!
//! +1: Create a 0/1 green Plant creature token.
//! −2: Put a +1/+1 counter on each creature you control.
//! −7: You gain X life and draw X cards, where X is the number of lands you control.
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: Nissa, Voice of Zendikar
static PLANT: CardDef = Token::PlantToken.card();

pub static CARD: CardDef = Printed::NissaVoiceOfZendikar
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &PLANT, 1)),
        Ability::activated(Cost::loyalty(-2)).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::activated(Cost::loyalty(-7))
            .where_x()
            .effect(&sequence(&[
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ]))),
                },
                Effect::Draw {
                    player: you(),
                    count: Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ]))),
                },
            ])),
    ])
    .card()
    .creating(&[&PLANT]);
