// Generated from the card store by `just card header`: notes go below the end marker.
//! Let's Play a Game {3}{B}
//! Sorcery
//!
//! Delirium — Choose one. If there are four or more card types among cards in your graveyard,
//! choose one or more instead.
//! • Creatures your opponents control get -1/-1 until end of turn.
//! • Each opponent discards two cards.
//! • Each opponent loses 3 life and you gain 3 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::LetsPlayAGame
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &modify(
                    permanents(Filter::All(&[
                        creature(),
                        Filter::Whose(&Players::EachOpponent),
                    ])),
                    &[Modification::ModifyPt(-1, -1)],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(&discard(each_opponent(), 2), &[]),
            Mode::new(
                &sequence(&[lose_life(each_opponent(), 3), gain_life(you(), 3)]),
                &[],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: DELIRIUM,
            max: 3,
            optional: true,
        }),
    )])
    .card();
