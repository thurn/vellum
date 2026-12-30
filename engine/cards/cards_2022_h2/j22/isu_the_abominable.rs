// Generated from the card store by `just card header`: notes go below the end marker.
//! Isu the Abominable {3}{U}{U}
//! Legendary Snow Creature — Yeti, 5/5
//!
//! You may look at the top card of your library any time.
//! You may play snow lands and cast snow spells from the top of your library.
//! Whenever another snow permanent you control enters, you may pay {G}, {W}, or {U}. If you do, put
//! a +1/+1 counter on Isu.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SNOW: Filter = Filter::Supertypes(Supertypes::SNOW);

/// "{G}, {W}, or {U}."
const GREEN_WHITE_OR_BLUE: &[Cost] = &[
    Cost::mana(mana("{G}")),
    Cost::mana(mana("{W}")),
    Cost::mana(mana("{U}")),
];

const YOUR_OTHER_SNOW_PERMANENT_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[SNOW, yours()])),
);

pub static CARD: CardDef = Printed::IsuTheAbominable
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayMatchingLandsFrom {
                zone: Zone::Library,
                lands: SNOW,
            },
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: SNOW,
                pay_life: false,
            },
            when: When::AsUsual,
        })
        .in_paragraph_before(),
        Ability::triggered(&YOUR_OTHER_SNOW_PERMANENT_ENTERS).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::OneOf(GREEN_WHITE_OR_BLUE)]),
            ),
            if_then(if_you_do(), &add_counters(this(), CounterKind::PlusOne, 1)),
        ])),
    ])
    .card();
