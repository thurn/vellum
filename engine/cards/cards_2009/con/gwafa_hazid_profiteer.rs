// Generated from the card store by `just card header`: notes go below the end marker.
//! Gwafa Hazid, Profiteer {1}{W}{U}
//! Legendary Creature — Human Rogue, 2/2
//!
//! {W}{U}, {T}: Put a bribery counter on target creature you don't control. Its controller draws a
//! card.
//! Creatures with bribery counters on them can't attack or block.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BRIBED: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    with_counter(CounterKind::Bribery),
]));

pub static CARD: CardDef = Printed::GwafaHazidProfiteer
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Bribery, 1),
                draw(controller_of(target()), 1),
            ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(BRIBED),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(BRIBED),
            when: When::Never,
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
