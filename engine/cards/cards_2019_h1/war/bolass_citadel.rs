// Generated from the card store by `just card header`: notes go below the end marker.
//! Bolas's Citadel {3}{B}{B}{B}
//! Legendary Artifact
//!
//! You may look at the top card of your library any time.
//! You may play lands and cast spells from the top of your library. If you cast a spell this way,
//! pay life equal to its mana value rather than pay its mana cost.
//! {T}, Sacrifice ten nonland permanents: Each opponent loses 10 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BolassCitadel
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
                pay_life: true,
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_n(Filter::Not(&Filter::Types(Types::LAND)), 10),
        ]))
        .effect(&lose_life(each_opponent(), 10)),
    ])
    .card();
