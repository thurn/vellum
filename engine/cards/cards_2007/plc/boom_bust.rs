// Generated from the card store by `just card header`: notes go below the end marker.
//! Boom {1}{R}
//! Sorcery
//!
//! Destroy target land you control and target land you don't control.
//!
//! Bust {5}{R}
//! Sorcery
//!
//! Destroy all lands.
// End of the generated card header.
// Provisional (unread 939db7bb763b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BoomBust,
    PrintedShape::Boom,
    &[
        Printed::Boom.abilities(&[Ability::spell()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                ),
            ])
            .effect(&destroy(Objects::And(&target(), &nth_target(1))))]),
        Printed::Bust.abilities(&[
            Ability::spell().effect(&destroy(permanents(Filter::Types(Types::LAND))))
        ]),
    ],
);
