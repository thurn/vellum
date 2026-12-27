// Generated from the card store by `just card header`: notes go below the end marker.
//! Niblis of the Breath {2}{U}
//! Creature — Spirit, 2/1
//!
//! Flying
//! {U}, {T}: You may tap or untap target creature.
// End of the generated card header.
// Provisional (unread cf7e11916de5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NiblisOfTheBreath
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &if_else(
                    Condition::Is(target(), Filter::Tapped),
                    &Effect::Untap(target()),
                    &Effect::Tap(target()),
                ),
            ))],
    )
    .card();
