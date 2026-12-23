// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Man 2099 {U}{R}
//! Legendary Creature — Spider Human Hero, 2/3
//!
//! From the Future — You can't cast Spider-Man 2099 during your first, second, or third turns of
//! the game.
//! Double strike, vigilance
//! At the beginning of your end step, if you've played a land or cast a spell this turn from
//! anywhere other than your hand, Spider-Man 2099 deals damage equal to his power to any target.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SpiderMan2099
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::VIGILANCE))
    .cast_only_if(&Condition::NOT_IN_YOUR_FIRST_THREE_TURNS)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::PlayedFromElsewhere(Players::You))
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Power(this()),
            }),
    ])
    .card();
