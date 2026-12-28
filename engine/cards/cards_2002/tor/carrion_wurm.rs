// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Wurm {3}{B}{B}
//! Creature — Zombie Wurm, 6/5
//!
//! Whenever this creature attacks or blocks, any player may exile three cards from their graveyard.
//! If a player does, this creature assigns no combat damage this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrionWurm
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS.also(&Trigger::BLOCKS)).effect(&for_each_player(
            each_player(),
            &sequence(&[
                may_pay_cost(
                    that_player(),
                    Cost::part(&CostPart::exile(3, Zone::Graveyard, Filter::Any)),
                ),
                if_then(
                    Condition::Did,
                    &change_rule(
                        &assigns_combat_damage(Objects::This, Assigns::Nothing),
                        Duration::EndOfTurn,
                    ),
                ),
            ]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
