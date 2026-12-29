// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidus, Yuna's Guardian {G}{W}{U}
//! Legendary Creature — Human Warrior, 3/3
//!
//! At the beginning of combat on your turn, you may move a counter from target creature you control
//! onto a second target creature you control.
//! Cheer — Whenever one or more creatures you control with counters on them deal combat damage to a
//! player, you may draw a card and proliferate. Do this only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::TidusYunasGuardian
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .targeting(&[
                TargetSpec::one(TargetKind::Permanent, creature_you_control()),
                TargetSpec::one(TargetKind::Permanent, creature_you_control()).distinct(),
            ])
            .effect(&may(
                you(),
                &move_any_counter(target(), Objects::Target(SpecIx::new(1))),
            )),
        Ability::triggered(&Trigger::combat_damage_batch(
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::WithCounter(None),
            ]),
            Players::EachPlayer,
        ))
        .effect(&may(
            you(),
            &sequence(&[draw(you(), 1), Effect::Proliferate]),
        ))
        .do_only_once_each_turn(),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .flavor_words(&[FlavorWord::new(1, "Cheer")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
