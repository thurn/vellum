// Generated from the card store by `just card header`: notes go below the end marker.
//! Life of the Party {3}{R}
//! Creature — Elemental, 0/1
//!
//! First strike, trample, haste
//! Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of
//! creatures you control.
//! When this creature enters, if it's not a token, each opponent creates a token that's a copy of
//! it. The tokens are goaded for the rest of the game. (They attack each combat if able and attack
//! a player other than you if able.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LifeOfTheParty
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::HASTE)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Count(&permanents(Filter::All(&[creature(), yours()]))),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Not(&Condition::Token(this())))
            .effect(&sequence(&[
                create_copy(Players::EachOpponent, this()),
                goad_those_for_the_game(),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
