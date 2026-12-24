// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaea's Might {G}
//! Instant
//!
//! Domain — Target creature gets +1/+1 until end of turn for each basic land type among lands you
//! control.
// End of the generated card header.
// Provisional (unread d7b115736134, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaeasMight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                &Amount::Distinct(
                    Quality::BasicLandType,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            )],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Domain")])
    .card();
