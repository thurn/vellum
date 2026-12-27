// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of Cruelties {3}{B}{R}
//! Creature — Demon, 1/4
//!
//! First strike, deathtouch
//! This creature can only attack alone.
//! Whenever this creature attacks a player and isn't blocked, that player's life total becomes 1.
//! This creature assigns no combat damage this combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterOfCruelties
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FIRST_STRIKE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OnlyAttacksAlone(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::ATTACKS_A_PLAYER_AND_ISNT_BLOCKED).effect(&sequence(&[
            set_life(that_player(), Amount::Fixed(1)),
            change_rule(
                &assigns_combat_damage(Objects::This, Assigns::Nothing),
                Duration::EndOfCombat,
            ),
        ])),
    ])
    .card();
