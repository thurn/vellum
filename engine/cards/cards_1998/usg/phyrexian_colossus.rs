// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Colossus {7}
//! Artifact Creature — Phyrexian Golem, 8/8
//!
//! This creature doesn't untap during your untap step.
//! Pay 8 life: Untap this creature.
//! This creature can't be blocked except by three or more creatures.
// End of the generated card header.
// Provisional (unread e696d204cc38, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianColossus
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::Life(8)])).effect(&Effect::Untap(this())),
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtLeast(3))),
    ])
    .card();
