// Generated from the card store by `just card header`: notes go below the end marker.
//! Benevolent Unicorn {1}{W}
//! Creature — Unicorn, 1/2
//!
//! If a spell would deal damage to a permanent or player, it deals that much damage minus 1 to that
//! permanent or player instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::DamageMatch;

/// "A spell would deal damage to a permanent or player": an ability of a permanent is no spell.
static BY_A_SPELL: DamageMatch = DamageMatch {
    source: Filter::InZone(Zone::Stack),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::BenevolentUnicorn
    .abilities(&[Ability::replacing(&Replacement::deals_less(&BY_A_SPELL, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const UNICORN: &str = Card::BenevolentUnicorn;
    const BOLT: &str = Card::LightningBolt;
    const PESTILENCE: &str = Card::Pestilence;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a spell deals 1 less damage to a player, for each Unicorn")
            .interaction(&[BOLT])
            .battlefield(P0, &[UNICORN, UNICORN, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
            ]),
        // The Pestilence is no spell, so its 1 damage is dealt.
        Scenario::new("an ability of a permanent deals all of its damage")
            .interaction(&[PESTILENCE])
            .battlefield(P0, &[UNICORN, PESTILENCE, Card::Swamp])
            .actions(&[
                ME.activates(PESTILENCE, 1),
                Resolve,
                ME.life(19),
                THEM.life(19),
            ]),
    ];
}
