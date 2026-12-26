// Generated from the card store by `just card header`: notes go below the end marker.
//! Traxos, Scourge of Kroog {4}
//! Legendary Artifact Creature — Dragon Construct, 7/7
//!
//! Trample
//! Traxos enters tapped and doesn't untap during your untap step.
//! Whenever you cast a historic spell, untap Traxos. (Artifacts, legendaries, and Sagas are
//! historic.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TraxosScourgeOfKroog
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))
            .effect(&Effect::Untap(this())),
    ])
    .card();
