// Generated from the card store by `just card header`: notes go below the end marker.
//! Glarb, Calamity's Augur {B}{G}{U}
//! Legendary Creature — Frog Wizard Noble, 2/4
//!
//! Deathtouch
//! You may look at the top card of your library any time.
//! You may play lands and cast spells with mana value 4 or greater from the top of your library.
//! {T}: Surveil 2.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LOOK_AT_TOP: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
    when: When::AsUsual,
};
static PLAY_LANDS_FROM_TOP: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::PlayLandsFrom(Zone::Library),
    when: When::AsUsual,
};
static CAST_FROM_TOP: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastFromLibraryTop {
        spells: mana_value_at_least(4),
        pay_life: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::GlarbCalamitysAugur
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::rule_change(&LOOK_AT_TOP),
        Ability::rule_change(&PLAY_LANDS_FROM_TOP),
        Ability::rule_change(&CAST_FROM_TOP),
        Ability::activated(Cost::TAP).effect(&surveil(you(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
