// Generated from the card store by `just card header`: notes go below the end marker.
//! Traveling Chocobo {2}{G}
//! Creature — Bird, 3/2
//!
//! You may look at the top card of your library any time.
//! You may play lands and cast Bird spells from the top of your library.
//! If a land or Bird you control entering the battlefield causes a triggered ability of a permanent
//! you control to trigger, that ability triggers an additional time.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BIRD: Filter = Filter::Subtype(Subtype::Bird);

/// "If a land or Bird you control entering the battlefield causes a triggered ability of a
/// permanent you control to trigger, that ability triggers an additional time."
static ENTERING_TRIGGERS_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::Permanents(yours()),
        cause: TriggerCause::PermanentEntering(&Filter::All(&[
            Filter::AnyOf(&[land(), BIRD]),
            yours(),
        ])),
        spells: false,
        another: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::TravelingChocobo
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
                spells: BIRD,
                pay_life: false,
            },
            when: When::AsUsual,
        })
        .in_paragraph_before(),
        Ability::rule_change(&ENTERING_TRIGGERS_AGAIN),
    ])
    .card();
