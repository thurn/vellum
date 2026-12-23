// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyskipper Duo {4}{U}
//! Creature — Bird Frog, 3/3
//!
//! Flying
//! When this creature enters, exile up to one other target creature you control. Return it to the
//! battlefield under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The delayed ability is ability 1. It carries the exiled object across the delay.
pub static CARD: CardDef = Printed::SkyskipperDuo
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[exile(target()), delay_with(1, those())])).target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::All(&[creature(), yours()]))
                .other(),
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
