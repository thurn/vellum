// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Elemental {5}{U}
//! Creature — Elemental, 3/4
//!
//! Flying
//! {U}, Exile the top card of your library: Tap target creature with flying.
//! {U}, Exile the top card of your library: If the exiled card is a snow land, this creature gets
//! +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COST: Cost = Cost::of(mana("{U}"), &[CostPart::ExileTop(1)]);

pub static CARD: CardDef = Printed::StormElemental
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(COST)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Keywords(Keywords::FLYING)]),
            ))
            .effect(&Effect::Tap(target())),
        Ability::activated(COST).effect(&if_then(
            Condition::Is(
                Objects::Paid(CostAction::Exile),
                Filter::All(&[
                    Filter::Supertypes(Supertypes::SNOW),
                    Filter::Types(Types::LAND),
                ]),
            ),
            &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STORM: &str = Card::StormElemental;

    pub const SCENARIOS: &[Scenario] = &[
        // The first card is a snow land, the second a land that isn't snow. Each activation asks
        // of the card that it exiled itself, and they resolve in the other order.
        Scenario::new("Storm Elemental's two activations each ask of their own exiled card")
            .battlefield(P0, &[STORM, Card::Island, Card::Island])
            .library(P0, &[Card::SnowCoveredIsland, Card::Forest, Card::Forest])
            .actions(&[
                ME.activates(STORM, 1),
                ME.has(Zone::Exile, Card::SnowCoveredIsland, 1),
                ME.activates(STORM, 1),
                ME.has(Zone::Exile, Card::Forest, 1),
                Resolve,
                ME.pt(STORM, 3, 4),
                Resolve,
                ME.pt(STORM, 4, 5),
            ]),
        Scenario::new("Storm Elemental gets nothing for a snow creature")
            .interaction(&[Card::FrostpeakYeti])
            .battlefield(P0, &[STORM, Card::Island])
            .library(P0, &[Card::FrostpeakYeti, Card::Forest])
            .actions(&[
                ME.activates(STORM, 1),
                ME.has(Zone::Exile, Card::FrostpeakYeti, 1),
                Resolve,
                ME.pt(STORM, 3, 4),
            ]),
        // The card is a new object in the graveyard, so it is judged as it last was in exile (see
        // CR 608.2h).
        Scenario::new("Storm Elemental remembers a snow land that has left exile")
            .interaction(&[Card::PullFromEternity])
            .battlefield(P0, &[STORM, Card::Island])
            .battlefield(P1, &[Card::Plains])
            .hand(P1, &[Card::PullFromEternity])
            .library(P0, &[Card::SnowCoveredIsland, Card::Forest])
            .actions(&[
                ME.activates(STORM, 1),
                THEM.casts(Card::PullFromEternity),
                Resolve,
                ME.has(Zone::Graveyard, Card::SnowCoveredIsland, 1),
                ME.pt(STORM, 4, 5),
            ]),
        // A land to play, so that the player is given priority.
        Scenario::new("Storm Elemental's abilities need a card in the library")
            .battlefield(P0, &[STORM, Card::Island])
            .library(P0, &[])
            .hand(P0, &[Card::Island])
            .actions(&[ME.can_activate(STORM, false)]),
    ];
}
