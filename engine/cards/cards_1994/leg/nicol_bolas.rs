// Generated from the card store by `just card header`: notes go below the end marker.
//! Nicol Bolas {2}{U}{U}{B}{B}{R}{R}
//! Legendary Creature — Elder Dragon, 7/7
//!
//! Flying
//! At the beginning of your upkeep, sacrifice Nicol Bolas unless you pay {U}{B}{R}.
//! Whenever Nicol Bolas deals damage to an opponent, that player discards their hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::NicolBolas
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{U}{B}{R}"))),
            Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT).effect(&Effect::Discard {
                player: that_player(),
                count: Amount::Count(&hand_of(&Players::ThatPlayer)),
            }),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
