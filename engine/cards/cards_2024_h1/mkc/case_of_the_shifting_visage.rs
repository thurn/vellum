// Generated from the card store by `just card header`: notes go below the end marker.
//! Case of the Shifting Visage {1}{U}{U}
//! Enchantment — Case
//!
//! At the beginning of your upkeep, surveil 1.
//! To solve — There are fifteen or more cards in your graveyard. (If unsolved, solve at the
//! beginning of your end step.)
//! Solved — Whenever you cast a nonlegendary creature spell, copy that spell. (The copy becomes a
//! token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A nonlegendary creature spell".
const NONLEGENDARY_CREATURE: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
    ]),
);

pub static CARD: CardDef = Printed::CaseOfTheShiftingVisage
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&surveil(you(), 1)),
        Ability::to_solve(&Condition::Compare(
            Amount::Count(&cards_in(Zone::Graveyard, &Players::You, Filter::Any)),
            Comparison::AtLeast,
            Amount::Fixed(15),
        )),
        Ability::triggered(&NONLEGENDARY_CREATURE)
            .solved()
            .effect(&copy_spell_keeping_targets(Objects::TriggeredOn)),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();
