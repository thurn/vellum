// Generated from the card store by `just card header`: notes go below the end marker.
//! Belbe, Corrupted Observer {B}{G}
//! Legendary Creature — Phyrexian Zombie Elf, 2/2
//!
//! At the beginning of each postcombat main phase, the active player adds {C}{C} for each of your
//! opponents who lost life this turn. (Damage causes loss of life.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BelbeCorruptedObserver
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PostcombatMain, Players::EachPlayer)).effect(
            &add_mana_of_kind(
                that_player(),
                ManaColor::Colorless,
                Amount::Times(
                    2,
                    &Amount::PlayersWho(
                        Players::EachOpponent,
                        &Condition::LostLifeThisTurn(Players::You),
                    ),
                ),
            ),
        ),
    ])
    .card();
