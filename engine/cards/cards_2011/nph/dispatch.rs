// Generated from the card store by `just card header`: notes go below the end marker.
//! Dispatch {W}
//! Instant
//!
//! Tap target creature.
//! Metalcraft — If you control three or more artifacts, exile that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const METALCRAFT: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::Dispatch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Tap(target()),
            if_then(METALCRAFT, &exile(target())),
        ]))])
    .flavor_words(&[FlavorWord::last(0, "Metalcraft")])
    .card();
