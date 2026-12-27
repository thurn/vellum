// Generated from the card store by `just card header`: notes go below the end marker.
//! Crush Underfoot {1}{R}
//! Kindred Instant — Giant
//!
//! Choose a Giant creature you control. It deals damage equal to its power to target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrushUnderfoot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            choose(
                you(),
                permanents(Filter::All(&[
                    creature(),
                    Filter::Subtype(Subtype::Giant),
                    yours(),
                ])),
                Prompt::new(Purpose::Choose).most(1),
            ),
            damage_from(
                those(),
                &Recipients::Permanents(target()),
                Amount::Power(those()),
            ),
        ]))])
    .card();
