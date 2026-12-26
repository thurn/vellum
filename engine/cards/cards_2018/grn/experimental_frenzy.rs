// Generated from the card store by `just card header`: notes go below the end marker.
//! Experimental Frenzy {3}{R}
//! Enchantment
//!
//! You may look at the top card of your library any time.
//! You may play lands and cast spells from the top of your library.
//! You can't play lands or cast spells from your hand.
//! {3}{R}: Destroy this enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExperimentalFrenzy
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Library),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Any,
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayFromZone {
                zones: ZoneSet::of(Zone::Hand),
            },
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{3}{R}"))).effect(&destroy(this())),
    ])
    .card();
