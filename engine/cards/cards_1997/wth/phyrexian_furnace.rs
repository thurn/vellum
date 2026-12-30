// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Furnace {1}
//! Artifact
//!
//! {T}: Exile the bottom card of target player's graveyard.
//! {1}, Sacrifice this artifact: Exile target card from a graveyard. Draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianFurnace
    .abilities(&[
        Ability::activated(Cost::part(&CostPart::TAP))
            .target(&TargetSpec::player())
            .effect(&exile(Objects::GraveyardBottom(&target_player()))),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&sequence(&[exile(target()), draw(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FURNACE: &str = Card::PhyrexianFurnace;
    const CREATURE: &str = Prop::Vanilla;
    const OTHER: &str = Prop::Flier;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        // A graveyard is listed from the top, so the last card listed has been there longest.
        Scenario::new("the oldest card of the target player's graveyard is exiled")
            .at(3, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[FURNACE])
            .graveyard(P1, &[CREATURE, ISLAND, OTHER])
            .graveyard(P0, &[CREATURE])
            .actions(&[
                ME.activates(FURNACE, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Exile, OTHER, 1),
                THEM.has(Zone::Graveyard, CREATURE, 1),
                THEM.has(Zone::Graveyard, ISLAND, 1),
                ME.has(Zone::Graveyard, CREATURE, 1),
            ]),
        Scenario::new("its controller's own graveyard can be targeted")
            .at(3, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[FURNACE])
            .graveyard(P0, &[CREATURE, ISLAND])
            .actions(&[
                ME.activates(FURNACE, 0),
                ME.targets_player(ME),
                Resolve,
                ME.has(Zone::Exile, ISLAND, 1),
                ME.has(Zone::Graveyard, CREATURE, 1),
            ]),
        Scenario::new("an empty graveyard gives nothing to exile")
            .at(3, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[FURNACE])
            .actions(&[
                ME.activates(FURNACE, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.controls(FURNACE, 1),
            ]),
    ];
}
