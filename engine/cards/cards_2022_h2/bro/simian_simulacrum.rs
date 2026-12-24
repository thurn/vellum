// Generated from the card store by `just card header`: notes go below the end marker.
//! Simian Simulacrum {3}
//! Artifact Creature — Ape, 2/1
//!
//! When this creature enters, put two +1/+1 counters on target creature you control.
//! Unearth {2}{G}{G} ({2}{G}{G}: Return this card from your graveyard to the battlefield. It gains
//! haste. Exile it at the beginning of the next end step or if it would leave the battlefield.
//! Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (unread 7e81219c9b31, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimianSimulacrum
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
        Ability::unearth(mana("{2}{G}{G}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
