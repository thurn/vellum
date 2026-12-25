// Generated from the card store by `just card header`: notes go below the end marker.
//! Evil Eye of Urborg {4}{B}
//! Creature — Eye, 6/3
//!
//! Non-Eye creatures you control can't attack.
//! Whenever this creature becomes blocked by a creature, destroy that creature.
// End of the generated card header.
// Provisional (unread 4eb4e78b76ae, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvilEyeOfUrborg
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Eye)),
                Filter::Whose(&Players::You),
            ]))),
            when: When::Never,
        }),
        Ability::triggered(&const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) })
            .effect(&destroy(that_card())),
    ])
    .card();
