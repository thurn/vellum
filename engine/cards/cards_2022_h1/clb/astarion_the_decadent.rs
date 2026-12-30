// Generated from the card store by `just card header`: notes go below the end marker.
//! Astarion, the Decadent {4}{W}{B}
//! Legendary Creature — Vampire Elf Rogue, 4/4
//!
//! Deathtouch, lifelink
//! At the beginning of your end step, choose one —
//! • Feed — Target opponent loses life equal to the amount of life they lost this turn.
//! • Friends — You gain life equal to the amount of life you gained this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FEED: Effect = Effect::LoseLife {
    player: target_player(),
    amount: Amount::Tally(target_player(), Tally::LifeLost, Span::ThisTurn),
};

const FRIENDS: Effect = Effect::GainLife {
    player: Players::You,
    amount: Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
};

/// A mode with the name printed before it.
const fn named(
    name: &'static str,
    effect: &'static Effect,
    targets: &'static [TargetSpec],
) -> Mode {
    Mode::new(effect, targets).costed(ManaCost::NONE, Some(name))
}

pub static CARD: CardDef = Printed::AstarionTheDecadent
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).choosing(
            &Modal::choose_one(&[
                named("Feed", &FEED, &[TargetSpec::opponent()]),
                named("Friends", &FRIENDS, &[]),
            ]),
        ),
    ])
    .card();
