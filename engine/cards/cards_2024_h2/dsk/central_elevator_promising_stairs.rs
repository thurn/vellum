// Generated from the card store by `just card header`: notes go below the end marker.
//! Central Elevator {3}{U}
//! Enchantment — Room
//!
//! When you unlock this door, search your library for a Room card that doesn't have the same name
//! as a Room you control, reveal it, put it into your hand, then shuffle.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Promising Stairs {2}{U}
//! Enchantment — Room
//!
//! At the beginning of your upkeep, surveil 1. You win the game if there are eight or more
//! different names among unlocked doors of Rooms you control.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ROOMS_YOU_CONTROL: Objects =
    permanents(Filter::All(&[Filter::Subtype(Subtype::Room), yours()]));

pub static CARD: CardDef = room(&doors(
    Card::CentralElevatorPromisingStairs,
    &halves(
        Printed::CentralElevator.abilities(&[when_unlocked(&search(
            you(),
            Filter::All(&[
                Filter::Subtype(Subtype::Room),
                Filter::Not(&Filter::SameNameAs(&ROOMS_YOU_CONTROL)),
            ]),
            Found::RevealToHand,
        ))]),
        Printed::PromisingStairs.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::You,
        ))
        .effect(&sequence(&[
            surveil(you(), 1),
            if_then(
                Condition::Compare(
                    Amount::Distinct(Quality::Name, &ROOMS_YOU_CONTROL),
                    Comparison::AtLeast,
                    Amount::Fixed(8),
                ),
                &Effect::Turn(TurnEffect::WinGame(Players::You)),
            ),
        ]))]),
    ),
));
