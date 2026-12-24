// Generated from the card store by `just card header`: notes go below the end marker.
//! Violent Impact {3}{R}
//! Sorcery
//!
//! Destroy target artifact or land.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread aeb898e49c95, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViolentImpact
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
            ))
            .effect(&destroy(target())),
        Ability::cycling(mana("{2}")),
    ])
    .card();
