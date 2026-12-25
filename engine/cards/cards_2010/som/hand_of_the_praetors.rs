// Generated from the card store by `just card header`: notes go below the end marker.
//! Hand of the Praetors {3}{B}
//! Creature — Phyrexian Zombie, 3/2
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! Other creatures you control with infect get +1/+1.
//! Whenever you cast a creature spell with infect, target player gets a poison counter.
// End of the generated card header.
// Provisional (unread 65898b638bae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::INFECT),
        ])
    },
);

pub static CARD: CardDef = Printed::HandOfThePraetors
    .keywords(Keywords::INFECT)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::INFECT),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::player())
            .effect(&add_player_counters(
                target_player(),
                CounterKind::Poison,
                1,
            )),
    ])
    .card();
