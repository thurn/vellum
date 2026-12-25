// Generated from the card store by `just card header`: notes go below the end marker.
//! Drag to the Bottom {2}{B}{B}
//! Sorcery
//!
//! Domain — Each creature gets -X/-X until end of turn, where X is 1 plus the number of basic land
//! types among lands you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragToTheBottom
    .abilities(&[Ability::spell().where_x().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::minus_pt_by(
            &Amount::Plus(
                1,
                &Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            ),
            &Amount::Plus(
                1,
                &Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            ),
        )],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Domain")])
    .card();
