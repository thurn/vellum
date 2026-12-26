// Generated from the card store by `just card header`: notes go below the end marker.
//! Lose Focus {1}{U}
//! Instant
//!
//! Replicate {U} (When you cast this spell, copy it for each time you paid its replicate cost. You
//! may choose new targets for the copies.)
//! Counter target spell unless its controller pays {2}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoseFocus
    .casting(&[CastingOption::Replicate {
        cost: mana("{U}"),
        parts: &[],
    }])
    .abilities(&[
        Ability::replicate(),
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{2}"))),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
