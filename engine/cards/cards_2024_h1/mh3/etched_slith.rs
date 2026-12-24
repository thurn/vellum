// Generated from the card store by `just card header`: notes go below the end marker.
//! Etched Slith {1}{B}
//! Artifact Creature — Phyrexian Slith, 1/1
//!
//! Menace
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it. When you do,
//! you may remove a counter from another target permanent or opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtchedSlith
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            reflexive(Condition::DidEach, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(TargetKind::PermanentOrOpponent, Filter::Any).other())
            .effect(&sequence(&[
                remove_up_to_counters(target(), None, 1),
                remove_a_player_counter(target_player()),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
