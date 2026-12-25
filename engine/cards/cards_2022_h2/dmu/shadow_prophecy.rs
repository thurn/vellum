// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow Prophecy {2}{B}
//! Instant
//!
//! Domain — Look at the top X cards of your library, where X is the number of basic land types
//! among lands you control. Put up to two of them into your hand and the rest into your graveyard.
//! You lose 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowProphecy
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        dig_looking(
            you(),
            Amount::Distinct(
                Quality::BasicLandType,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ),
            Taken::Choose(&Choose {
                count: 2,
                up_to: true,
                filter: Filter::Any,
                to: PutTo::Hand { reveal: false },
                different: None,
            }),
            LibraryRest::Graveyard,
        ),
        lose_life(you(), 2),
    ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[2])
        .joined(&[Join::Stop, Join::Stop])])
    .flavor_words(&[FlavorWord::new(0, "Domain")])
    .card();
