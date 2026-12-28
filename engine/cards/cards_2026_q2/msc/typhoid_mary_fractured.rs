// Generated from the card store by `just card header`: notes go below the end marker.
//! Typhoid Mary, Fractured {1}{B}{R}
//! Legendary Creature — Mutant Villain, 3/3
//!
//! Whenever Typhoid Mary attacks, choose one at random. If you discarded a card this turn, you
//! choose one instead.
//! • Mary — Create a Treasure token.
//! • Typhoid Mary — Draw a card.
//! • Bloody Mary — Each opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "If you discarded a card this turn, you choose one instead."
static YOU_CHOOSE: ExtraModes = ExtraModes::choose_instead(Condition::Compare(
    Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
));

/// A mode with the name printed before it.
const fn named(name: &'static str, effect: &'static Effect) -> Mode {
    Mode::new(effect, &[]).costed(ManaCost::NONE, Some(name))
}

pub static CARD: CardDef = Printed::TyphoidMaryFractured
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).choosing(
        &Modal::choose_one_at_random(&[
            named("Mary", &create_tokens(you(), &TREASURE, 1)),
            named("Typhoid Mary", &draw(you(), 1)),
            named(
                "Bloody Mary",
                &sequence(&[lose_life(each_opponent(), 2), gain_life(you(), 2)]),
            ),
        ])
        .with_extra(&YOU_CHOOSE),
    )])
    .card()
    .creating(&[&TREASURE]);
