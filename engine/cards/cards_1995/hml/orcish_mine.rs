// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcish Mine {1}{R}{R}
//! Enchantment — Aura
//!
//! Enchant land
//! This Aura enters with three ore counters on it.
//! At the beginning of your upkeep and whenever enchanted land becomes tapped, remove an ore
//! counter from this Aura.
//! When the last ore counter is removed from this Aura, destroy enchanted land and this Aura deals
//! 2 damage to that land's controller.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const LAND_TAPPED: Trigger = Trigger::becomes_tapped(Subject::AttachedTo);
const UPKEEP_OR_TAPPED: Trigger = Trigger::step(TurnStep::Upkeep, Players::You).also(&LAND_TAPPED);

pub static CARD: CardDef = Printed::OrcishMine
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Ore,
            &Amount::Fixed(3),
        )),
        Ability::triggered(&UPKEEP_OR_TAPPED).effect(&remove_counters(this(), CounterKind::Ore, 1)),
        Ability::triggered(&Trigger::last_counter_removed(CounterKind::Ore)).effect(&sequence(&[
            destroy(Objects::AttachedTo),
            deal_damage_to(controller_of(Objects::AttachedTo), 2),
        ])),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(3)
            .joined(&[Join::And])
            .refers(&[(3, Reference::That(ReferenceNoun::Land))]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an indestructible land's controller is dealt the damage all the same")
                .interaction(&[Card::DarksteelCitadel])
                .hand(P0, &[Card::OrcishMine])
                .battlefield(P0, &[Card::Mountain; 3])
                .battlefield(P1, &[Card::DarksteelCitadel])
                .library(P0, &[Card::Mountain; 4])
                .library(P1, &[Card::Mountain; 4])
                .actions(&[
                    ME.casts(Card::OrcishMine),
                    ME.targets(Card::DarksteelCitadel),
                    Resolve,
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    advance_to(5, TurnStep::Upkeep),
                    Resolve,
                    advance_to(7, TurnStep::Upkeep),
                    Resolve,
                    Resolve,
                    THEM.life(18),
                    THEM.controls(Card::DarksteelCitadel, 1),
                ]),
        ];
}
