// Generated from the card store by `just card header`: notes go below the end marker.
//! Shield Broker {3}{U}{U}
//! Creature — Octopus Advisor, 3/4
//!
//! When this creature enters, put a shield counter on target noncommander creature you don't
//! control. You gain control of that creature for as long as it has a shield counter on it. (If it
//! would be dealt damage or destroyed, remove a shield counter from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldBroker
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
                Filter::Not(&Filter::Commander),
            ]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::Shield, 1),
            modify(
                target(),
                &[Modification::Control],
                Duration::WhileAffectedHas(CounterKind::Shield),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop]).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .card();
