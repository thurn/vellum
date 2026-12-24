// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleansing Wildfire {1}{R}
//! Sorcery
//!
//! Destroy target land. Its controller may search their library for a basic land card, put it onto
//! the battlefield tapped, then shuffle.
//! Draw a card.
// End of the generated card header.
// Provisional (unread c7fe8599edcb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CleansingWildfire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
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
            draw(you(), 1),
        ]))])
    .card();
