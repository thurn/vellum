// Generated from the card store by `just card header`: notes go below the end marker.
//! Rivalry {2}{R}
//! Enchantment
//!
//! At the beginning of each player's upkeep, if that player controls more lands than each other
//! player, this enchantment deals 2 damage to them.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_LANDS: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &Players::ThatPlayer,
    filter: Filter::Types(Types::LAND),
});

const YOUR_LANDS: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &Players::You,
    filter: Filter::Types(Types::LAND),
});

pub static CARD: CardDef = Printed::Rivalry
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::Compare(
                THEIR_LANDS,
                Comparison::MoreThan,
                Amount::Most(Players::EachOther(&Players::ThatPlayer), &YOUR_LANDS),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Fixed(2),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
