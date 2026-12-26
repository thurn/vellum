// Generated from the card store by `just card header`: notes go below the end marker.
//! Labyrinth Raptor {B}{R}
//! Creature — Nightmare Dinosaur, 2/2
//!
//! Menace
//! Whenever a creature you control with menace becomes blocked, defending player sacrifices a
//! creature of their choice that's blocking it.
//! {B}{R}: Creatures you control with menace get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const MENACING: Filter = Filter::All(&[creature(), yours(), Filter::Keywords(Keywords::MENACE)]);

const BLOCKED: Trigger = Trigger::of(
    TriggerEvent::BecomesBlocked { by: None },
    Subject::A(MENACING),
);

pub static CARD: CardDef = Printed::LabyrinthRaptor
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&BLOCKED).effect(&sequence(&[
            choose(
                defending_player(),
                permanents(Filter::All(&[
                    creature(),
                    Filter::InCombatWith(CombatSide::Blocking, &Objects::TriggeredOn),
                ])),
                Prompt::new(Purpose::Sacrifice).most(1),
            ),
            sacrifice(those()),
        ])),
        Ability::activated(Cost::mana(mana("{B}{R}"))).effect(&modify(
            permanents(MENACING),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
