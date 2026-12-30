// Generated from the card store by `just card header`: notes go below the end marker.
//! Suffocation {1}{U}
//! Instant
//!
//! Cast this spell only if you were dealt damage this turn by a red instant or sorcery spell.
//! Suffocation deals 4 damage to the controller of the last red instant or sorcery spell that dealt
//! damage to you this turn.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RED_INSTANT_OR_SORCERY: Filter =
    Filter::All(&[Filter::Colors(Colors::RED), instant_or_sorcery()]);

pub static CARD: CardDef = Printed::Suffocation
    .cast_only_if(&Condition::DamageHistory(PlayerDamage::BySpellThisTurn(
        &RED_INSTANT_OR_SORCERY,
    )))
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(Players::Who(
                    &Players::EachPlayer,
                    &Condition::DamageHistory(PlayerDamage::ControlledLastSpell(
                        &RED_INSTANT_OR_SORCERY,
                    )),
                )),
                amount: Amount::Fixed(4),
            },
            delay(1),
        ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
