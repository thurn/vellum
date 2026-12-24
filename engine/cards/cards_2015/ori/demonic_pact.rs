// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Pact {2}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, choose one that hasn't been chosen —
//! • This enchantment deals 4 damage to any target and you gain 4 life.
//! • Target opponent discards two cards.
//! • Draw two cards.
//! • You lose the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PACT: Modal = Modal::choose(
    ModeCount::ONE_UNCHOSEN,
    &[
        Mode::new(
            &sequence(&[deal_damage_to_any_target(4), gain_life(you(), 4)]),
            &[TargetSpec::any_target()],
        ),
        Mode::new(&discard(target_player(), 2), &[TargetSpec::opponent()]),
        Mode::new(&draw(you(), 2), &[]),
        Mode::new(&lose_game(you()), &[]),
    ],
);

pub static CARD: CardDef = Printed::DemonicPact
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).choosing(&PACT),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
