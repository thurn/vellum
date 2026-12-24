// Generated from the card store by `just card header`: notes go below the end marker.
//! Gimbal, Gremlin Prodigy {2}{G}{U}{R}
//! Legendary Creature — Gremlin Artificer, 4/4
//!
//! Artifact creatures you control have trample.
//! At the beginning of your end step, create a 0/0 red Gremlin artifact creature token. Put X +1/+1
//! counters on it, where X is the number of differently named artifact tokens you control.
// End of the generated card header.
// Provisional (unread 96676c2eb9c8, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gimbal, Gremlin Prodigy
static GREMLIN: CardDef = Token::GremlinToken.card();

pub static CARD: CardDef = Printed::GimbalGremlinProdigy
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .where_x()
            .effect(&sequence(&[
                create_tokens(you(), &GREMLIN, 1),
                Effect::AddCounters {
                    objects: those(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Distinct(
                        Quality::Name,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                            Filter::Token,
                        ])),
                    ),
                },
            ])),
    ])
    .card()
    .creating(&[&GREMLIN]);
