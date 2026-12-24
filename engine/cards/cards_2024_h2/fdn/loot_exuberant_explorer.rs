// Generated from the card store by `just card header`: notes go below the end marker.
//! Loot, Exuberant Explorer {2}{G}
//! Legendary Creature — Beast Noble, 1/4
//!
//! You may play an additional land on each of your turns.
//! {4}{G}{G}, {T}: Look at the top six cards of your library. You may reveal a creature card with
//! mana value less than or equal to the number of lands you control from among them and put it onto
//! the battlefield. Put the rest on the bottom in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Objects = permanents(Filter::All(&[land(), yours()]));

const CHEAP_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Count(&LANDS)),
    ),
]);

pub static CARD: CardDef = Printed::LootExuberantExplorer
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of(mana("{4}{G}{G}"), &[CostPart::TAP])).effect(&dig_choose(
            you(),
            6,
            &Choose {
                count: 1,
                up_to: true,
                filter: CHEAP_CREATURE,
                to: PutTo::Battlefield { tapped: false },
                different: None,
            },
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
