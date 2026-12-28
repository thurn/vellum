// Generated from the card store by `just card header`: notes go below the end marker.
//! Falcon, Winged Wonder {4}{U}
//! Legendary Creature — Human Hero, 3/4
//!
//! Flying
//! Avian Telepathy — When Falcon enters, create Redwing, a legendary 1/1 blue Bird Scout creature
//! token with flying and "Whenever Redwing attacks, surveil 1." (Look at the top card of your
//! library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Falcon, Winged Wonder
static REDWING: CardDef = Token::Redwing
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&surveil(you(), 1))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

pub static CARD: CardDef = Printed::FalconWingedWonder
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &REDWING, 1))])
    .flavor_words(&[FlavorWord::new(0, "Avian Telepathy")])
    .card()
    .creating(&[&REDWING]);
