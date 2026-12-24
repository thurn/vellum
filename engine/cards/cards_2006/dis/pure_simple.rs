// Generated from the card store by `just card header`: notes go below the end marker.
//! Pure {1}{R}{G}
//! Sorcery
//!
//! Destroy target multicolored permanent.
//!
//! Simple {1}{G}{W}
//! Sorcery
//!
//! Destroy all Auras and Equipment.
// End of the generated card header.
// Provisional (unread b4490e81cf8d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::PureSimple,
    PrintedShape::Pure,
    &[
        Printed::Pure.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Multicolored,
            ))
            .effect(&destroy(target()))]),
        Printed::Simple.abilities(&[Ability::spell().effect(&destroy(permanents(Filter::AnyOf(
            &[
                Filter::Subtype(Subtype::Aura),
                Filter::Subtype(Subtype::Equipment),
            ],
        ))))]),
    ],
);
