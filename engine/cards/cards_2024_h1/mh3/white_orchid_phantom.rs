// Generated from the card store by `just card header`: notes go below the end marker.
//! White Orchid Phantom {W}{W}
//! Creature — Spirit Knight, 2/2
//!
//! Flying, first strike
//! When this creature enters, destroy up to one target nonbasic land. Its controller may search
//! their library for a basic land card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhiteOrchidPhantom
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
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
