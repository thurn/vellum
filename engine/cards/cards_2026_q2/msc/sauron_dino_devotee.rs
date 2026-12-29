// Generated from the card store by `just card header`: notes go below the end marker.
//! Sauron, Dino Devotee {3}{G}{G}
//! Legendary Creature — Dinosaur Vampire Villain, 4/4
//!
//! Flying
//! Whenever Sauron enters or attacks, choose one —
//! • Cure Cancer — You gain 3 life.
//! • Turn People into Dinosaurs — Put a saurian counter on another target creature. It's a green
//! Dinosaur with base power and toughness 5/5 for as long as it has a saurian counter on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(&gain_life(you(), 3), &[]).costed(ManaCost::NONE, Some("Cure Cancer")),
    Mode::new(
        &sequence(&[
            add_counters(target(), CounterKind::Saurian, 1),
            modify(
                target(),
                &[
                    Modification::SetColors(Colors::GREEN),
                    Modification::SetSubtype(Subtype::Dinosaur),
                    Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                ],
                Duration::WhileAffectedHas(CounterKind::Saurian),
            ),
        ]),
        &[TargetSpec::creature().other()],
    )
    .costed(ManaCost::NONE, Some("Turn People into Dinosaurs")),
]);

pub static CARD: CardDef = Printed::SauronDinoDevotee
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&ENTERS_OR_ATTACKS).choosing(&MODAL)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
