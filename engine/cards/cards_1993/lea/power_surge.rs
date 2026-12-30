// Generated from the card store by `just card header`: notes go below the end marker.
//! Power Surge {R}{R}
//! Enchantment
//!
//! At the beginning of each player's upkeep, this enchantment deals X damage to that player, where
//! X is the number of untapped lands they controlled at the beginning of this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PowerSurge
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .where_x()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::UntappedLandsAsTurnBegan(Players::ThatPlayer),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // P1's lands are counted before their untap step, so the tapped one is left out.
        Scenario::new("Power Surge counts the lands that were untapped as the turn began")
            .battlefield(P0, &[Card::PowerSurge])
            .battlefield(P1, &[Card::Mountain, Card::Mountain])
            .permanents(P1, &[Permanent::new(Card::Mountain).tapped()])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[advance_to(2, TurnStep::PrecombatMain), THEM.life(18)]),
    ];
}
