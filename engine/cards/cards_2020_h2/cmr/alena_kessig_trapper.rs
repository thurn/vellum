// Generated from the card store by `just card header`: notes go below the end marker.
//! Alena, Kessig Trapper {4}{R}
//! Legendary Creature — Human Scout, 4/3
//!
//! First strike
//! {T}: Add an amount of {R} equal to the greatest power among creatures you control that entered
//! this turn.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread 9cddd705bbf3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlenaKessigTrapper
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Red,
                Amount::Greatest(
                    Stat::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::EnteredThisTurn,
                    ])),
                ),
            )],
        ),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
