// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazduhr the Abbot {3}{W}{W}
//! Legendary Creature — Human Cleric, 2/5
//!
//! {X}, {T}: The next X damage that would be dealt this turn to target white creature you control
//! is dealt to Hazduhr instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HazduhrTheAbbot
    .abilities(
        &[Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::WHITE),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&redirect_next_from_target_to_this(RedirectedAmount::Of(
                &Amount::X,
            )))],
    )
    .card();
