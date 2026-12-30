// Generated from the card store by `just card header`: notes go below the end marker.
//! Circling Vultures {B}
//! Creature — Bird, 3/2
//!
//! Flying
//! You may discard this card any time you could cast an instant.
//! At the beginning of your upkeep, sacrifice this creature unless you exile the top creature card
//! of your graveyard.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CirclingVultures
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::discard_as_special_action(),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::part(&CostPart::ExileTopOfGraveyard {
                count: 1,
                filter: Filter::Types(Types::CREATURE),
            }),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VULTURES: &str = Card::CirclingVultures;
    const CREATURE: &str = Prop::Vanilla;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        // The second discard, with nobody passing in between, shows that the player keeps priority,
        // and the third card, still in hand, keeps them from passing at the end.
        Scenario::new("discarded on the opponent's turn with a spell on the stack")
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[VULTURES, VULTURES, VULTURES])
            .hand(P1, &[CREATURE])
            .battlefield(P1, &[ISLAND; 3])
            .actions(&[
                THEM.casts(CREATURE),
                ME.activates(VULTURES, 0),
                ME.has(Zone::Graveyard, VULTURES, 1),
                stack(1),
                ME.activates(VULTURES, 0),
                ME.has(Zone::Graveyard, VULTURES, 2),
                stack(1),
            ]),
        Scenario::new("split second does not stop the discard")
            .interaction(&[Card::SuddenShock])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[VULTURES, VULTURES])
            .hand(P1, &[Card::SuddenShock])
            .battlefield(P1, &[Card::Mountain; 2])
            .actions(&[
                THEM.casts(Card::SuddenShock),
                THEM.targets_player(ME),
                ME.activates(VULTURES, 0),
                ME.has(Zone::Graveyard, VULTURES, 1),
                stack(1),
            ]),
        Scenario::new("exiling the top creature card under another card keeps it")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[VULTURES])
            .graveyard(P0, &[ISLAND, CREATURE])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.controls(VULTURES, 1),
                ME.has(Zone::Exile, CREATURE, 1),
                ME.has(Zone::Graveyard, ISLAND, 1),
            ]),
        Scenario::new("the upkeep prompt offers the nearer of two creature cards")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[VULTURES])
            .graveyard(P0, &[ISLAND, CREATURE, VULTURES])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.has(Zone::Exile, CREATURE, 1),
                ME.has(Zone::Graveyard, VULTURES, 1),
            ]),
        Scenario::new("with no creature card in the graveyard it is sacrificed")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[VULTURES])
            .graveyard(P0, &[ISLAND])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Graveyard, VULTURES, 1),
                ME.has(Zone::Graveyard, ISLAND, 1),
            ]),
        // The ruling: "If the creature is no longer on the battlefield when the ability resolves, you
        // may still perform the action if you want." Its own card is then the top creature card.
        Scenario::new("one that died in response is the card its trigger exiles")
            .interaction(&[Card::LightningBolt])
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[VULTURES])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .graveyard(P0, &[CREATURE])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.targets(VULTURES),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has(Zone::Exile, VULTURES, 1),
                ME.has(Zone::Graveyard, CREATURE, 1),
            ]),
        Scenario::new("declining to exile the creature card sacrifices it")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[VULTURES])
            .graveyard(P0, &[CREATURE])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.no(),
                ME.has(Zone::Graveyard, VULTURES, 1),
                ME.has(Zone::Graveyard, CREATURE, 1),
            ]),
    ];
}
