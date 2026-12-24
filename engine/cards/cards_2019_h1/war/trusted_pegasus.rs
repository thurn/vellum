// Generated from the card store by `just card header`: notes go below the end marker.
//! Trusted Pegasus {2}{W}
//! Creature — Pegasus, 2/2
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Whenever this creature attacks, target attacking creature without flying gains flying until end
//! of turn.
// End of the generated card header.
// Provisional (unread c9cddca77c88, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrustedPegasus
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
