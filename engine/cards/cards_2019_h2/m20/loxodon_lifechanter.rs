// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Lifechanter {5}{W}
//! Creature — Elephant Cleric, 4/6
//!
//! When this creature enters, you may have your life total become the total toughness of creatures
//! you control.
//! {5}{W}: This creature gets +X/+X until end of turn, where X is your life total.
// End of the generated card header.
// Provisional (unread 9ddfd02ea23c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoxodonLifechanter
    .abilities(&[
        when_enters(&may(
            you(),
            &set_life(
                you(),
                Amount::Toughness(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            ),
        )),
        Ability::activated(Cost::mana(mana("{5}{W}")))
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Life(Players::You),
                    &Amount::Life(Players::You),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
