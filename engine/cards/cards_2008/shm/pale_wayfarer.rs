// Generated from the card store by `just card header`: notes go below the end marker.
//! Pale Wayfarer {5}{W}{W}
//! Creature — Spirit Giant, 4/4
//!
//! {2}{W}{W}, {Q}: Target creature gains protection from the color of its controller's choice until
//! end of turn. ({Q} is the untap symbol.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PaleWayfarer
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}{W}"), &[CostPart::UNTAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                choose_value(controller_of(target()), ChosenKind::Color),
                modify(
                    target(),
                    &[Modification::AddProtection(Protection::ChosenColor)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
