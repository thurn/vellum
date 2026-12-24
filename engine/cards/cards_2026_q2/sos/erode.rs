// Generated from the card store by `just card header`: notes go below the end marker.
//! Erode {W}
//! Instant
//!
//! Destroy target creature or planeswalker. Its controller may search their library for a basic
//! land card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread ac0d178fa646, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Erode
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            may(
                controller_of(target()),
                &search(
                    controller_of(target()),
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    Found::OntoBattlefieldTapped,
                ),
            ),
        ]))])
    .card();
