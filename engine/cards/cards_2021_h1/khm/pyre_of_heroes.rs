// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyre of Heroes {2}
//! Artifact
//!
//! {2}, {T}, Sacrifice a creature: Search your library for a creature card that shares a creature
//! type with the sacrificed creature and has mana value equal to 1 plus that creature's mana value.
//! Put that card onto the battlefield, then shuffle. Activate only as a sorcery.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The sacrificed creature".
const SACRIFICED: Objects = Objects::Paid(CostAction::Sacrifice);

pub static CARD: CardDef = Printed::PyreOfHeroes
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ],
    ))
    .effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::SharesCreatureTypeWithObjects(&SACRIFICED),
            Filter::stat(
                Stat::ManaValue,
                Comparison::Equal,
                StatValue::Amount(&Amount::Plus(1, &Amount::ManaValue(SACRIFICED))),
            ),
        ]),
        Found::ThatCardOntoBattlefield,
    ))
    .as_a_sorcery()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PYRE: &str = Card::PyreOfHeroes;
    /// A Goblin of mana value 1.
    const RAIDER: &str = Card::RagingGoblin;
    /// A Goblin Warrior of mana value 2.
    const PIKER: &str = Card::GoblinPiker;
    /// A Bear of mana value 2.
    const BEARS: &str = Prop::GreenCreature;
    /// A Shapeshifter of mana value 1 with every creature type.
    const CHANGELING: &str = Card::UniversalAutomaton;
    const LANDS: &[&str] = &[PYRE, Card::Mountain, Card::Mountain];

    pub const SCENARIOS: &[Scenario] = &[
        // Of a Goblin that costs 1, one that costs 2 and a Bear that costs 2, one can be found.
        Scenario::new(
            "the creature found shares a type with the sacrificed one and costs one more",
        )
        .interaction(&[RAIDER, PIKER])
        .battlefield(P0, LANDS)
        .permanents(P0, &[Permanent::new(RAIDER)])
        .library(P0, &[RAIDER, BEARS, PIKER])
        .actions(&[
            ME.activates(PYRE, 0),
            ME.has(Zone::Graveyard, RAIDER, 1),
            Resolve,
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.picks_up_to(PIKER),
            ME.controls(PIKER, 1),
            ME.has(Zone::Library, BEARS, 1),
        ]),
        // No card is left behind, so its type and its mana value of 0 are read as they last were.
        Scenario::new("a sacrificed Goblin token finds a Goblin of mana value 1")
            .interaction(&[RAIDER, PIKER, Card::MoggWarMarshal])
            .battlefield(P0, LANDS)
            .permanents(P0, &[Permanent::token("Goblin Token")])
            .graveyard(P0, &[Card::MoggWarMarshal])
            .library(P0, &[PIKER, BEARS, RAIDER])
            .actions(&[
                ME.activates(PYRE, 0),
                Resolve,
                ME.deciding(DecisionKind::ChooseUpTo, 2),
                ME.picks_up_to(RAIDER),
                ME.controls(RAIDER, 1),
            ]),
        Scenario::new("a sacrificed changeling shares a type with every creature")
            .interaction(&[CHANGELING, PIKER])
            .battlefield(P0, LANDS)
            .permanents(P0, &[Permanent::new(CHANGELING)])
            .library(P0, &[BEARS, PIKER, Card::Forest])
            .actions(&[
                ME.activates(PYRE, 0),
                Resolve,
                ME.deciding(DecisionKind::ChooseUpTo, 3),
                ME.picks_up_to(BEARS),
                ME.controls(BEARS, 1),
            ]),
    ];
}
