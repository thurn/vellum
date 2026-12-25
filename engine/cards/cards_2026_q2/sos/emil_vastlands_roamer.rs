// Generated from the card store by `just card header`: notes go below the end marker.
//! Emil, Vastlands Roamer {2}{G}
//! Legendary Creature — Elf Druid, 3/3
//!
//! Creatures you control with +1/+1 counters on them have trample.
//! {4}{G}, {T}: Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it,
//! where X is the number of differently named lands you control.
// End of the generated card header.
// Provisional (unread 79f3f5f50025, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Emil, Vastlands Roamer
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::EmilVastlandsRoamer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::activated(Cost::of(mana("{4}{G}"), &[CostPart::TAP]))
            .where_x()
            .effect(&sequence(&[
                create_tokens(you(), &FRACTAL, 1),
                Effect::AddCounters {
                    objects: those(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Distinct(
                        Quality::Name,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::LAND),
                            Filter::Whose(&Players::You),
                        ])),
                    ),
                },
            ])),
    ])
    .card()
    .creating(&[&FRACTAL]);
