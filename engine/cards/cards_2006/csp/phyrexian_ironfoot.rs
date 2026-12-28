// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Ironfoot {3}
//! Snow Artifact Creature — Phyrexian Construct, 3/4
//!
//! This creature doesn't untap during your untap step.
//! {1}{S}: Untap this creature. ({S} can be paid with one mana from a snow source.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianIronfoot
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{1}{S}"))).effect(&Effect::Untap(this())),
    ])
    .card();
