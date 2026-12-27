// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Bloodletting {3}{R}{R}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! If a source would deal damage to enchanted player, it deals double that damage to that player
//! instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TO_ENCHANTED_PLAYER: DamageMatch = DamageMatch {
    to: Some(Recipients::Players(Players::Enchanted)),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::CurseOfBloodletting
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::replacing(&damage_times(&TO_ENCHANTED_PLAYER, 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfBloodletting;
    const RIFT: &str = Card::FlameRift;

    pub const SCENARIOS: &[Scenario] = &[
        // Flame Rift deals 4 damage to each player.
        Scenario::new("damage to the enchanted player is doubled and yours is not")
            .interaction(&[RIFT])
            .battlefield(P0, &[Card::Mountain; 7])
            .hand(P0, &[CURSE, RIFT])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(RIFT),
                Resolve,
                ME.life(16),
                THEM.life(12),
            ]),
    ];
}
