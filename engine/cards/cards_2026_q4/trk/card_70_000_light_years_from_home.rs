// Generated from the card store by `just card header`: notes go below the end marker.
//! 70,000 Light-Years from Home {1}{W}
//! Sorcery
//!
//! Exile target creature or Spacecraft. Its controller may search their library for a basic land
//! card, reveal it, put it into their hand, then shuffle.
// End of the generated card header.
// Provisional (unread 38a4c2f89a99, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Card70000LightYearsFromHome
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Spacecraft),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            may(
                controller_of(target()),
                &search(
                    controller_of(target()),
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    Found::RevealToHand,
                ),
            ),
        ]))])
    .card();
