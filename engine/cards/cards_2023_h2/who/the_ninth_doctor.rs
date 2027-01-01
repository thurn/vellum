// Generated from the card store by `just card header`: notes go below the end marker.
//! The Ninth Doctor {1}{U}{R}
//! Legendary Creature — Time Lord Doctor, 2/4
//!
//! Haste
//! Into the TARDIS — Whenever The Ninth Doctor becomes untapped during your untap step, you get an
//! additional upkeep step after this step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheNinthDoctor
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .triggers_while(&during(
            Some(Players::You),
            TurnPoint::Step(TurnStep::Untap),
        ))
        .effect(&Effect::Turn(TurnEffect::AdditionalStep(TurnStep::Upkeep)))])
    .flavor_words(&[FlavorWord::new(0, "Into the TARDIS")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOCTOR: &str = Card::TheNinthDoctor;
    const ARENA: &str = Card::PhyrexianArena;

    /// P0 has an upkeep trigger that costs 1 life, so their life counts their upkeeps.
    const fn counting_upkeeps(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[ARENA])
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[ARENA])
            .library(P0, &[Prop::Vanilla; 6])
            .library(P1, &[Prop::Vanilla; 6])
    }

    pub const SCENARIOS: &[Scenario] = &[
        counting_upkeeps("untapping in your untap step gives a second upkeep")
            .permanents(P0, &[Permanent::new(DOCTOR).tapped()])
            .actions(&[
                ME.chooses(DecisionKind::TriggerOrder, DOCTOR),
                advance_to(3, TurnStep::PrecombatMain),
                ME.life(18),
            ]),
        counting_upkeeps("another permanent untapping gives no second upkeep")
            .battlefield(P0, &[ARENA, DOCTOR])
            .permanents(P0, &[Permanent::new(Prop::Vanilla).tapped()])
            .actions(&[advance_to(3, TurnStep::PrecombatMain), ME.life(19)]),
    ];
}
