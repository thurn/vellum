// Generated from the card store by `just card header`: notes go below the end marker.
//! Lim-Dûl's Hex {1}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, for each player, this enchantment deals 1 damage to that player
//! unless they pay {B} or {3}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "{B} or {3}".
const B_OR_3: Cost = Cost::part(&CostPart::OneOf(&[
    Cost::mana(mana("{B}")),
    Cost::mana(mana("{3}")),
]));

const PING: Effect = unless(
    &Effect::DealDamage {
        amount: Amount::Fixed(1),
        to: Recipients::Players(Players::ThatPlayer),
    },
    that_player(),
    B_OR_3,
);

pub static CARD: CardDef = Printed::LimDulsHex
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&for_each_player(Players::EachPlayer, &PING)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
