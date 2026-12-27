// Generated from the card store by `just card header`: notes go below the end marker.
//! Martial Coup {X}{W}{W}
//! Sorcery
//!
//! Create X 1/1 white Soldier creature tokens. If X is 5 or more, destroy all other creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printing as made by: Martial Coup
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::MartialCoup
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens_arriving(you(), &SOLDIER, Amount::X, Arrival::NONE),
        if_then(
            Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(5)),
            &destroy(except_those(&permanents(Filter::Types(Types::CREATURE)))),
        ),
    ]))])
    .card()
    .creating(&[&SOLDIER]);
