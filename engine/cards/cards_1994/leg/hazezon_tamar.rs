// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazezon Tamar {4}{R}{G}{W}
//! Legendary Creature — Human Warrior, 2/4
//!
//! When Hazezon enters, create X 1/1 Sand Warrior creature tokens that are red, green, and white at
//! the beginning of your next upkeep, where X is the number of lands you control at that time.
//! When Hazezon leaves the battlefield, exile all Sand Warriors.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SAND_WARRIOR: CardDef = Token::SandWarriorToken.card();

pub static CARD: CardDef = Printed::HazezonTamar
    .abilities(&[
        when_enters(&delay(1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next()).effect(
            &create_tokens_arriving(
                you(),
                &SAND_WARRIOR,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
                Arrival::NONE,
            ),
        ),
        Ability::triggered(&Trigger::LEAVES).effect(&exile(permanents(Filter::All(&[
            Filter::Subtype(Subtype::Sand),
            Filter::Subtype(Subtype::Warrior),
        ])))),
    ])
    .card()
    .creating(&[&SAND_WARRIOR]);
