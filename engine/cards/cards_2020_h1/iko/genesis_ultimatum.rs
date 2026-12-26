// Generated from the card store by `just card header`: notes go below the end marker.
//! Genesis Ultimatum {G}{G}{U}{U}{U}{R}{R}
//! Sorcery
//!
//! Look at the top five cards of your library. Put any number of permanent cards from among them
//! onto the battlefield and the rest into your hand. Exile Genesis Ultimatum.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PERMANENTS: Choose = Choose {
    count: u8::MAX,
    up_to: true,
    filter: Filter::Types(Types::PERMANENT),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

pub static CARD: CardDef = Printed::GenesisUltimatum
    .abilities(&[Ability::spell().effect(&sequence(&[
        dig_choose(you(), 5, &PERMANENTS, LibraryRest::Hand),
        exile(this()),
    ]))])
    .card();
