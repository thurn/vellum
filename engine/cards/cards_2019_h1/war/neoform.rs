// Generated from the card store by `just card header`: notes go below the end marker.
//! Neoform {G}{U}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Search your library for a creature card with mana value equal to 1 plus the sacrificed
//! creature's mana value, put that card onto the battlefield with an additional +1/+1 counter on
//! it, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ONE_MORE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::stat(
        Stat::ManaValue,
        Comparison::Equal,
        StatValue::Amount(&Amount::Plus(
            1,
            &Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
        )),
    ),
]);

pub static CARD: CardDef = Printed::Neoform
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&search(
        you(),
        ONE_MORE,
        Found::OntoBattlefieldWithCounters {
            kind: CounterKind::PlusOne,
            count: 1,
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NEOFORM: &str = Card::Neoform;
    /// A Goblin of mana value 1.
    const RAIDER: &str = Card::RagingGoblin;
    /// A creature of mana value 2.
    const PIKER: &str = Card::GoblinPiker;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the creature found costs one more and enters untapped with a counter")
                .battlefield(P0, &[Card::Forest, Card::Island])
                .permanents(P0, &[Permanent::new(RAIDER)])
                .hand(P0, &[NEOFORM])
                .library(P0, &[RAIDER, PIKER])
                .actions(&[
                    ME.casts(NEOFORM),
                    ME.has(Zone::Graveyard, RAIDER, 1),
                    Resolve,
                    ME.picks_up_to(PIKER),
                    ME.controls(PIKER, 1),
                    ME.tapped(PIKER, 0),
                    ME.counters(PIKER, CounterKind::PlusOne, 1),
                ]),
        ];
}
