// Generated from the card store by `just card header`: notes go below the end marker.
//! Morlun, Devourer of Spiders {X}{B}{B}
//! Legendary Creature — Vampire Villain, 2/1
//!
//! Lifelink
//! Morlun enters with X +1/+1 counters on him.
//! When Morlun enters, he deals X damage to target opponent.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MorlunDevourerOfSpiders
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::X,
            }),
    ])
    .card();
