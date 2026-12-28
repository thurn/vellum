// Generated from the card store by `just card header`: notes go below the end marker.
//! Jadzia Dax, Living Legacy {1}{G}
//! Legendary Creature — Trill Scientist, 0/1
//!
//! At the beginning of your first main phase, put a +1/+1 counter on Jadzia Dax, then add an amount
//! of {G} equal to the number of counters on her.
//! Transfer Symbiont — {2}{G}, Discard this card: Put two +1/+1 counters on target creature.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JadziaDaxLivingLegacy
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                add_mana_of_kind(you(), ManaColor::Green, Amount::AllCounters(&Objects::This)),
            ]),
        ),
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Transfer Symbiont")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::JadziaDaxLivingLegacy;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the first main phase adds a counter and that much green mana")
                .permanents(P0, &[Permanent::new(SELF).sick()])
                .library(P0, &[Card::Island; 3])
                .library(P1, &[Card::Island; 3])
                .actions(&[
                    advance_to(3, TurnStep::PrecombatMain),
                    Resolve,
                    ME.counters(SELF, CounterKind::PlusOne, 1),
                    ME.mana(ManaColor::Green, 1),
                ]),
        ];
}
