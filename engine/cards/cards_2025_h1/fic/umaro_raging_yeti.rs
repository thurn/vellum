// Generated from the card store by `just card header`: notes go below the end marker.
//! Umaro, Raging Yeti {5}{R}
//! Legendary Creature — Yeti Berserker, 6/6
//!
//! Trample
//! At the beginning of combat on your turn, choose one at random —
//! • Other creatures you control get +3/+0 and gain trample until end of turn.
//! • Discard your hand, then draw four cards.
//! • Umaro deals 5 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose_one_at_random(&[
    Mode::new(
        &modify(
            Objects::Other(&permanents(creature_you_control())),
            &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ),
        &[],
    ),
    Mode::new(
        &sequence(&[
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            draw(you(), 4),
        ]),
        &[],
    ),
    Mode::new(&deal_damage_to_any_target(5), &[TargetSpec::any_target()]),
]);

pub static CARD: CardDef = Printed::UmaroRagingYeti
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .choosing(&MODES),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
