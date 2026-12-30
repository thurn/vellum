// Generated from the card store by `just card header`: notes go below the end marker.
//! Szat's Will {4}{B}
//! Instant
//!
//! Choose one. If you control a commander as you cast this spell, you may choose both instead.
//! • Each opponent sacrifices a creature they control with the greatest power.
//! • Exile all opponents' graveyards, then create X 0/1 black Thrull creature tokens, where X is
//! the greatest power among creature cards exiled this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THRULL: CardDef = Token::ThrullToken.card();

pub static CARD: CardDef = Printed::SzatsWill
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &sacrifice_chosen(
                    each_opponent(),
                    Filter::All(&[
                        creature(),
                        Filter::GreatestOfController(Stat::Power, Types::CREATURE),
                    ]),
                    1,
                ),
                &[],
            ),
            Mode::new(
                &sequence(&[
                    exile(cards_in(Zone::Graveyard, &each_opponent(), Filter::Any)),
                    create_tokens_arriving(
                        you(),
                        &THRULL,
                        Amount::Greatest(
                            Stat::Power,
                            &matching(&Objects::ExiledThisWay, creature()),
                        ),
                        Arrival::NONE,
                    ),
                ]),
                &[],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: exists(&permanents(Filter::All(&[yours(), Filter::Commander]))),
            max: 2,
            optional: true,
        }),
    )])
    .card()
    .creating(&[&THRULL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
