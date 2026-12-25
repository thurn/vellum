// Generated from the card store by `just card header`: notes go below the end marker.
//! Case of the Locked Hothouse {3}{G}
//! Enchantment — Case
//!
//! You may play an additional land on each of your turns.
//! To solve — You control seven or more lands. (If unsolved, solve at the beginning of your end
//! step.)
//! Solved — You may look at the top card of your library any time, and you may play lands and cast
//! creature and enchantment spells from the top of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LANDS: Objects = permanents(Filter::All(&[land(), yours()]));

const SEVEN_LANDS: Condition = Condition::Compare(
    Amount::Count(&YOUR_LANDS),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::CaseOfTheLockedHothouse
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::to_solve(&SEVEN_LANDS),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        })
        .solved(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Library),
            when: When::AsUsual,
        })
        .solved(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Types(Types::CREATURE.union(Types::ENCHANTMENT)),
                pay_life: false,
            },
            when: When::AsUsual,
        })
        .solved(),
    ])
    .card();
