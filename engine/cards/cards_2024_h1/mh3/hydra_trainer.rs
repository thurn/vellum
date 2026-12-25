// Generated from the card store by `just card header`: notes go below the end marker.
//! Hydra Trainer {1}{G}
//! Creature — Human Warrior, 1/1
//!
//! You may exert this creature as it attacks. When you do, target creature gets +X/+X until end of
//! turn, where X is the number of counters on permanents you control. (An exerted creature won't
//! untap during your next untap step.)
//! {2}{G}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of counters on permanents you control".
static COUNTERS: Amount = Amount::AllCounters(&permanents(yours()));

pub static CARD: CardDef = Printed::HydraTrainer
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(&COUNTERS, &COUNTERS)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&Effect::Adapt(2)),
    ])
    .card();
