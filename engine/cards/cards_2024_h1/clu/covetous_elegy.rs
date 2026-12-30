// Generated from the card store by `just card header`: notes go below the end marker.
//! Covetous Elegy {4}{W}{B}
//! Sorcery
//!
//! Each player chooses up to two creatures they control, then sacrifices the rest. Then you create
//! a tapped Treasure token for each creature your opponents control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::CovetousElegy
    .abilities(&[Ability::spell().effect(&sequence(&[
        keep_up_to_sacrifice_rest(each_player(), creature(), 2),
        create_tokens_arriving(
            you(),
            &TREASURE,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]))),
            Arrival::TAPPED,
        ),
    ]))])
    .card()
    .creating(&[&TREASURE]);
