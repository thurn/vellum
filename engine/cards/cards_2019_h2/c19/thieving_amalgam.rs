// Generated from the card store by `just card header`: notes go below the end marker.
//! Thieving Amalgam {5}{B}{B}
//! Creature — Ape Snake, 6/7
//!
//! At the beginning of each opponent's upkeep, you manifest the top card of that player's library.
//! (Put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana
//! cost if it's a creature card.)
//! Whenever a creature you control but don't own dies, its owner loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{FaceDownWay, Manifest};

const THEIRS_UNDER_YOU: Filter = Filter::All(&[
    creature(),
    yours(),
    Filter::Not(&Filter::Owned(&Players::You)),
]);

pub static CARD: CardDef = Printed::ThievingAmalgam
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent)).effect(
            &Effect::Manifest(Manifest {
                player: Players::You,
                cards: top_of_library(&Players::ThatPlayer, 1),
                way: FaceDownWay::Manifest,
            }),
        ),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::A(THEIRS_UNDER_YOU),
        ))
        .effect(&sequence(&[
            lose_life(Players::OwnerOf(Objects::TriggeredOn), 2),
            gain_life(you(), 2),
        ])),
    ])
    .card();
