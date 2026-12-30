// Generated from the card store by `just card header`: notes go below the end marker.
//! Brokers Confluence {2}{G}{W}{U}
//! Instant
//!
//! Choose three. You may choose the same mode more than once.
//! • Proliferate. (Choose any number of permanents and/or players, then give each another counter
//! of each kind already there.)
//! • Target creature phases out. (Treat it and anything attached to it as though they don't exist
//! until its controller's next turn.)
//! • Counter target activated or triggered ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrokersConfluence
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::exactly(3),
            &[
                Mode::new(&Effect::Proliferate, &[]),
                Mode::new(&phase_out(target()), &[TargetSpec::creature()]),
                Mode::new(&counter(target()), &[TargetSpec::ability()]),
            ],
        )
        .repeating(),
    )])
    .card();
