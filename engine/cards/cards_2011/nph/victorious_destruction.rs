// Generated from the card store by `just card header`: notes go below the end marker.
//! Victorious Destruction {4}{R}
//! Sorcery
//!
//! Destroy target artifact or land. Its controller loses 1 life.
// End of the generated card header.
// Provisional (unread d2e6793ba862, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VictoriousDestruction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            lose_life(controller_of(target()), 1),
        ]))])
    .card();
