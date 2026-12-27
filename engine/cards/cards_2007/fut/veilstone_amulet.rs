// Generated from the card store by `just card header`: notes go below the end marker.
//! Veilstone Amulet {3}
//! Artifact
//!
//! Whenever you cast a spell, creatures you control can't be the targets of spells or abilities
//! your opponents control this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeilstoneAmulet
    .abilities(&[
        Ability::triggered(&Trigger::casts(you(), Filter::Any)).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::CantBeTargetedByOpponents(permanents(creature_you_control())),
                when: When::Never,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
