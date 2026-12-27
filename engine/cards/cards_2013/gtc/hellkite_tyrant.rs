// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellkite Tyrant {4}{R}{R}
//! Creature — Dragon, 6/5
//!
//! Flying, trample
//! Whenever this creature deals combat damage to a player, gain control of all artifacts that
//! player controls.
//! At the beginning of your upkeep, if you control twenty or more artifacts, you win the game.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellkiteTyrant
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&modify(
            permanents_controlled_by(&Players::ThatPlayer, Filter::Types(Types::ARTIFACT)),
            &[Modification::Control],
            Duration::Indefinite,
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(20),
            ))
            .effect(&win_game(you())),
    ])
    .card();
