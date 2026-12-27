// Generated from the card store by `just card header`: notes go below the end marker.
//! Everlasting Torment {2}{B/R}
//! Enchantment
//!
//! Players can't gain life.
//! Damage can't be prevented.
//! All damage is dealt as though its source had wither. (A source with wither deals damage to
//! creatures in the form of -1/-1 counters.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EverlastingTorment
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PreventDamage { combat_only: false },
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::DAMAGE_AS_WITHER),
            when: When::AsUsual,
        }),
    ])
    .card();
