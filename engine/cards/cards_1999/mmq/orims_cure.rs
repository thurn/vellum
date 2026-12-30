// Generated from the card store by `just card header`: notes go below the end marker.
//! Orim's Cure {1}{W}
//! Instant
//!
//! If you control a Plains, you may tap an untapped creature you control rather than pay this
//! spell's mana cost.
//! Prevent the next 4 damage that would be dealt to any target this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrimsCure
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage_to_any_target(4))])
    .casting(&[CastingOption::alternative_if(
        &exists(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Plains),
        ]))),
        ManaCost::NONE,
        &[CostPart::tap_n(creature(), 1)],
    )])
    .card();
