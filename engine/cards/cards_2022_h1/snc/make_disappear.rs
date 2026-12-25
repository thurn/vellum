// Generated from the card store by `just card header`: notes go below the end marker.
//! Make Disappear {1}{U}
//! Instant
//!
//! Casualty 1 (As you cast this spell, you may sacrifice a creature with power 1 or greater. When
//! you do, copy this spell and you may choose a new target for the copy.)
//! Counter target spell unless its controller pays {2}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MakeDisappear
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{2}")))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Casualty(1)])
    .card();
