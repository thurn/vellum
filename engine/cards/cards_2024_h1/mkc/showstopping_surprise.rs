// Generated from the card store by `just card header`: notes go below the end marker.
//! Showstopping Surprise {3}{R}{R}
//! Instant
//!
//! Choose target creature you control. Turn it face up if it's face down. Then it deals damage
//! equal to its power to each other creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each other creature".
const OTHERS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::OneOf(&target())),
]));

pub static CARD: CardDef = Printed::ShowstoppingSurprise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&sequence(&[
            turn_face_up(target()),
            damage_from(
                target(),
                &Recipients::Permanents(OTHERS),
                Amount::Power(target()),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
