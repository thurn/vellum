// Generated from the card store by `just card header`: notes go below the end marker.
//! Deluge of Doom {2}{B}
//! Sorcery
//!
//! All creatures get -X/-X until end of turn, where X is the number of card types among cards in
//! your graveyard.
// End of the generated card header.
// Provisional (unread 9a47f004136b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DelugeOfDoom
    .abilities(&[Ability::spell().where_x().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::minus_pt_by(
            &Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            &Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
