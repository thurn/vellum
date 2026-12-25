// Generated from the card store by `just card header`: notes go below the end marker.
//! Case of the Uneaten Feast {W}
//! Enchantment — Case
//!
//! Whenever a creature you control enters, you gain 1 life.
//! To solve — You've gained 5 or more life this turn. (If unsolved, solve at the beginning of your
//! end step.)
//! Solved — Sacrifice this Case: Creature cards in your graveyard gain "You may cast this card from
//! your graveyard" until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const YOUR_CREATURE_ENTERS: Trigger =
    Trigger::of(TriggerEvent::Enters, Subject::A(creature_you_control()));

const GAINED_FIVE: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(5),
);

pub static CARD: CardDef = Printed::CaseOfTheUneatenFeast
    .abilities(&[
        Ability::triggered(&YOUR_CREATURE_ENTERS).effect(&gain_life(you(), 1)),
        Ability::to_solve(&GAINED_FIVE),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .effect(&permit_cast(
                you(),
                cards_in(Zone::Graveyard, &Players::You, creature()),
                Duration::EndOfTurn,
                CastTerms::PLAIN,
            ))
            .solved(),
    ])
    .card();
