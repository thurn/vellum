// Generated from the card store by `just card header`: notes go below the end marker.
//! The Caretaker {5}{U}
//! Legendary Creature — Elemental, 5/6
//!
//! Vigilance, ward {2}
//! At the beginning of each end step, if you faced a dilemma this turn, target opponent exiles
//! cards from the top of their library until they exile a nonland card. You may cast that card
//! without paying its mana cost. (You face a dilemma as you choose one or more modes for a spell or
//! ability.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheCaretaker
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::DilemmasFaced, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::opponent())
            .effect(&Effect::ExileUntil {
                player: target_player(),
                matching: ExileMatch::Card {
                    filter: Filter::Not(&Filter::Types(Types::LAND)),
                    below: None,
                },
                when_found: &may_cast_free(you(), those()),
            }),
    ])
    .card();
