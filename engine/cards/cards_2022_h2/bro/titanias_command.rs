// Generated from the card store by `just card header`: notes go below the end marker.
//! Titania's Command {4}{G}{G}
//! Sorcery
//!
//! Choose two —
//! • Exile target player's graveyard. You gain 1 life for each card exiled this way.
//! • Search your library for up to two land cards, put them onto the battlefield tapped, then
//! shuffle.
//! • Create two 2/2 green Bear creature tokens.
//! • Put two +1/+1 counters on each creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEAR: CardDef = Token::BearToken.card();

pub static CARD: CardDef = Printed::TitaniasCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &sequence(&[
                    exile(Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        players: &target_player(),
                        filter: Filter::Any,
                    }),
                    Effect::GainLife {
                        player: you(),
                        amount: Amount::ThatMany,
                    },
                ]),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &Effect::Search {
                    player: you(),
                    filter: Filter::Types(Types::LAND),
                    count: Amount::Fixed(2),
                    found: Found::OntoBattlefieldTapped,
                },
                &[],
            ),
            Mode::new(&create_tokens(you(), &BEAR, 2), &[]),
            Mode::new(
                &add_counters(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    CounterKind::PlusOne,
                    2,
                ),
                &[],
            ),
        ],
    ))])
    .card()
    .creating(&[&BEAR]);
