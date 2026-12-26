// Generated from the card store by `just card header`: notes go below the end marker.
//! Captive Audience {5}{B}{R}
//! Enchantment
//!
//! This enchantment enters under the control of an opponent of your choice.
//! At the beginning of your upkeep, choose one that hasn't been chosen —
//! • Your life total becomes 4.
//! • Discard your hand.
//! • Each opponent creates five 2/2 black Zombie creature tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Captive Audience
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::CaptiveAudience
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_UNDER_CHOSEN_OPPONENT),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).choosing(
            &Modal::choose(
                ModeCount::ONE_UNCHOSEN,
                &[
                    Mode::new(&set_life(you(), Amount::Fixed(4)), &[]),
                    Mode::new(
                        &Effect::Discard {
                            player: you(),
                            count: Amount::Count(&hand_of(&Players::You)),
                        },
                        &[],
                    ),
                    Mode::new(&create_tokens(each_opponent(), &ZOMBIE, 5), &[]),
                ],
            ),
        ),
    ])
    .card()
    .creating(&[&ZOMBIE]);
