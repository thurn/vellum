// Generated from the card store by `just card header`: notes go below the end marker.
//! Nomads' Assembly {4}{W}{W}
//! Sorcery
//!
//! Create a 1/1 white Kor Soldier creature token for each creature you control.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Phase draft 2f9b443ad1a1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Nomads' Assembly
static KOR_SOLDIER: CardDef = Token::KorSoldierToken.card();

pub static CARD: CardDef = Printed::NomadsAssembly
    .abilities(&[
        Ability::spell().effect(&create_tokens_arriving(
            you(),
            &KOR_SOLDIER,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Arrival::NONE,
        )),
        Ability::rebound(),
    ])
    .card()
    .creating(&[&KOR_SOLDIER]);
