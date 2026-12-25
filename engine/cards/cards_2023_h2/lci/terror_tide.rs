// Generated from the card store by `just card header`: notes go below the end marker.
//! Terror Tide {2}{B}{B}
//! Sorcery
//!
//! Fathomless descent — All creatures get -X/-X until end of turn, where X is the number of
//! permanent cards in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerrorTide
    .abilities(&[Ability::spell().where_x().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::minus_pt_by(
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::PERMANENT),
            )),
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::PERMANENT),
            )),
        )],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Fathomless descent")])
    .card();
