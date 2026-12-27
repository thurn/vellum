// Generated from the card store by `just card header`: notes go below the end marker.
//! Captivating Glance {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your end step, clash with an opponent. If you win, gain control of enchanted
//! creature. Otherwise, that player gains control of enchanted creature. (Each clashing player
//! reveals the top card of their library, then puts that card on their choice of the top or bottom.
//! A player wins if their card had a greater mana value.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptivatingGlance
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            clash_with_an_opponent(),
            if_else(
                if_you_win_the_clash(),
                &modify(
                    Objects::AttachedTo,
                    &[Modification::Control],
                    Duration::Indefinite,
                ),
                &modify(
                    Objects::AttachedTo,
                    &[Modification::ControlBy(&Players::ClashOpponent)],
                    Duration::Indefinite,
                ),
            ),
        ])),
    ])
    .card();
