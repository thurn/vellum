// Generated from the card store by `just card header`: notes go below the end marker.
//! Simic Basilisk {4}{G}{G}
//! Creature — Basilisk Mutant, 0/0
//!
//! Graft 3 (This creature enters with three +1/+1 counters on it. Whenever another creature enters,
//! you may move a +1/+1 counter from this creature onto it.)
//! {1}{G}: Until end of turn, target creature with a +1/+1 counter on it gains "Whenever this
//! creature deals combat damage to a creature, destroy that creature at end of combat."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimicBasilisk
    .abilities(&[
        Ability::graft(3),
        Ability::graft_move(),
        Ability::activated(Cost::mana(mana("{1}{G}")))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                with_counter(CounterKind::PlusOne),
            ])))
            .effect(&modify(
                target(),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            )),
        // The delayed ability the granted ability creates (ability 3).
        Ability::triggered(
            &const { Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next() },
        )
        .effect(&destroy(Objects::Carried)),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE)
            .effect(&delay_with(3, Objects::TriggeredOn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
