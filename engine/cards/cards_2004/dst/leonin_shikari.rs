// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Shikari {1}{W}
//! Creature — Cat Soldier, 2/2
//!
//! You may activate equip abilities any time you could cast an instant.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninShikari
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Equip(EquipRule::Timing),
        when: When::AsInstant,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHIKARI: &str = Card::LeoninShikari;
    const SCIMITAR: &str = Prop::Equipment;
    /// An instant still castable afterwards, so that the turn waits for its player.
    const SHOCK: &str = Card::Shock;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Leonin Shikari lets you equip during an opponent's turn")
                .at(2, P1, TurnStep::PrecombatMain)
                .battlefield(P0, &[SHIKARI, SCIMITAR, Card::Mountain, Card::Mountain])
                .interaction(&[SHOCK])
                .hand(P0, &[SHOCK])
                .actions(&[
                    ME.activates(SCIMITAR, 1),
                    ME.tapped(Card::Mountain, 1),
                    Resolve,
                    ME.pt(SHIKARI, 3, 3),
                ]),
        ];
}
