// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Regulator {1}{W}{U}
//! Creature — Angel Advisor, 2/3
//!
//! Flying
//! When this creature enters, choose target creature you don't control and tap it. If you control a
//! creature with a counter on it, the chosen creature doesn't untap during its controller's next
//! untap step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COUNTERED: Objects = permanents(Filter::All(&[creature(), yours(), with_any_counter()]));

pub static CARD: CardDef = Printed::CelestialRegulator
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Not(&yours()),
        ])))
        .effect(&sequence(&[
            Effect::Tap(target()),
            if_then(
                Condition::Compare(
                    Amount::Count(&COUNTERED),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &skip_next_untap(target()),
            ),
        ]))])
    .card();
