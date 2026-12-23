// Generated from the card store by `just card header`: notes go below the end marker.
//! Professor's Warning {B}
//! Instant
//!
//! Choose one —
//! • Put a +1/+1 counter on target creature.
//! • Target creature gains indestructible until end of turn. (Damage and effects that say "destroy"
//! don't destroy it.)
// End of the generated card header.
// Phase draft 2232ad464005: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProfessorsWarning
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &add_counters(target(), CounterKind::PlusOne, 1),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ]))])
    .card();
