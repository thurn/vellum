// Generated from the card store by `just card header`: notes go below the end marker.
//! Reject {1}{U}
//! Instant
//!
//! Counter target creature or planeswalker spell unless its controller pays {3}. If that spell is
//! countered this way, exile it instead of putting it into its owner's graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reject
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&unless_its_controller_pays(
            &counter_and_exile(target()),
            ManaCost::generic(3),
        ))])
    .card();
