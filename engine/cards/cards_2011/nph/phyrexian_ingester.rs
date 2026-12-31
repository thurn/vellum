// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Ingester {6}{U}
//! Creature — Phyrexian Beast, 3/3
//!
//! Imprint — When this creature enters, you may exile target nontoken creature.
//! This creature gets +X/+Y, where X is the exiled creature card's power and Y is its toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The exiled creature card": a card that is no creature card in exile, such as a land that was
/// a creature on the battlefield, gives no bonus, as a ruling says.
const EXILED: Objects = matching(&exiled_with_this(), creature());

pub static CARD: CardDef = Printed::PhyrexianIngester
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .imprint()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
            ))
            .effect(&may(you(), &exile_linked(target()))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Power(EXILED),
                &Amount::Toughness(EXILED),
            )],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a blinked Phyrexian Ingester gets no power from its earlier exile")
            .interaction(&[Card::EliteVanguard, Card::Ephemerate])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Tundra,
                    Card::Tundra,
                    Card::Tundra,
                    Card::Tundra,
                    Card::Tundra,
                    Card::Tundra,
                    Card::Tundra,
                    Card::Tundra,
                    Card::EliteVanguard,
                ],
            )
            .hand(P0, &[Card::PhyrexianIngester, Card::Ephemerate])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::PhyrexianIngester),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Target, Card::EliteVanguard),
                Action::cast(P0, Card::Ephemerate),
                Action::choose(P0, DecisionKind::Target, Card::PhyrexianIngester),
                Action::choose(P0, DecisionKind::Target, Card::EliteVanguard),
                Action::answer(P0, DecisionKind::YesNo, Pick::No),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Elite Vanguard"),
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::PhyrexianIngester,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
            ]),
        Scenario::new("Phyrexian Ingester destroyed in response still exiles its target")
            .interaction(&[Card::UndergroundSea, Card::EliteVanguard, Card::DoomBlade])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::EliteVanguard,
                ],
            )
            .hand(P0, &[Card::PhyrexianIngester, Card::DoomBlade])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::PhyrexianIngester),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Target, Card::EliteVanguard),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::cast(P0, Card::DoomBlade),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Elite Vanguard"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Phyrexian Ingester"),
                    count: 1,
                }),
            ]),
    ];
}
