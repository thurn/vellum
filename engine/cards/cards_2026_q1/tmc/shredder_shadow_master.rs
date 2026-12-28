// Generated from the card store by `just card header`: notes go below the end marker.
//! Shredder, Shadow Master {3}{B}{B}
//! Legendary Creature — Human Ninja, 5/5
//!
//! Whenever Shredder attacks a player, for each other opponent, create a token that's a copy of
//! Shredder tapped and attacking that player, except it isn't legendary. Sacrifice those tokens at
//! end of combat.
//! Whenever Shredder deals combat damage to a player, that player loses half their life, rounded
//! up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The opponents other than the player that Shredder attacked.
const OTHER_OPPONENTS: Players = Players::Who(
    &Players::EachOpponent,
    &Condition::Not(&Condition::IsPlayer(Players::You, Players::ThatPlayer)),
);

pub static CARD: CardDef = Printed::ShredderShadowMaster
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS.attacking(Players::EachOpponent)).effect(&sequence(
            &[
                for_each_player(
                    OTHER_OPPONENTS,
                    &create_copies_arriving(
                        you(),
                        this(),
                        Amount::Fixed(1),
                        Some(ExceptIx::new(0)),
                        &Arrival::attacking_that_player(),
                    ),
                ),
                delay_with(1, those()),
            ],
        )),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::LoseLife {
            player: that_player(),
            amount: Amount::Half {
                of: &Amount::Life(that_player()),
                round_up: true,
            },
        }),
    ])
    .excepts(&[CopyException::NOT_LEGENDARY])
    .card();
