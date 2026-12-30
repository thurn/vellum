// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran Soldier {1}{W}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "Whenever this creature attacks a player, if no opponent has
//! more life than that player, for each opponent, create a 1/1 white Soldier creature token that's
//! tapped and attacking that opponent."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::VeteranSoldier
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::triggered(&Trigger::ATTACKS.attacking(Players::EachOpponent))
            .only_if(&Condition::DefenderAtMaxOpponentLife)
            .effect(&for_each_player(
                each_opponent(),
                &create_tokens_arriving(
                    you(),
                    &SOLDIER,
                    Amount::Fixed(1),
                    Arrival::attacking_that_player(),
                ),
            )),
    ])
    .card()
    .creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
