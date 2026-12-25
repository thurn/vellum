// Generated from the card store by `just card header`: notes go below the end marker.
//! Traxos, Scourge Eternal {4}
//! Legendary Artifact Creature — Dragon Construct, 5/4
//!
//! Trample
//! Traxos doesn't untap during your untap step.
//! Whenever you cast an artifact or creature spell, untap Traxos.
// End of the generated card header.
// Provisional (unread 075685e4d7b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TraxosScourgeEternal
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&Effect::Untap(this())),
    ])
    .card();
