// Generated from the card store by `just card header`: notes go below the end marker.
//! Terisiare's Devastation {X}{2}{B}{B}
//! Sorcery
//!
//! You lose X life and create X tapped Powerstone tokens. Then all creatures get -1/-1 until end of
//! turn for each artifact you control. (The tokens are artifacts with "{T}: Add {C}. This mana
//! can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Provisional (unread 5e099ebbd7b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::TerisiaresDevastation
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::LoseLife {
            player: you(),
            amount: Amount::X,
        },
        create_tokens_arriving(you(), &POWERSTONE, Amount::X, Arrival::TAPPED),
        modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::minus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
            )],
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::StopThen])])
    .card()
    .creating(&[&POWERSTONE]);
