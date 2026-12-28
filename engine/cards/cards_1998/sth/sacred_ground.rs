// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacred Ground {1}{W}
//! Enchantment
//!
//! Whenever a spell or ability an opponent controls causes a land to be put into your graveyard
//! from the battlefield, return that card to the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacredGround
    .abilities(&[
        Ability::triggered(&Trigger::put_into_graveyard_by_opponent(land()))
            .effect(&return_to_battlefield(that_card())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GROUND: &str = Card::SacredGround;
    const PLAINS: &str = Card::Plains;
    const MOUNTAIN: &str = Card::Mountain;
    const RAIN: &str = Card::StoneRain;
    const BOLT: &str = Card::LightningBolt;
    const FACTORY: &str = Card::MishrasFactory;

    /// P1's turn, with three Mountains and `spell` in their hand, against P0's Sacred Ground and Plains.
    const fn against(name: &'static str, spell: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .hand(P1, spell)
            .battlefield(P0, &[GROUND, PLAINS])
    }

    pub const SCENARIOS: &[Scenario] = &[
        against("a land an opponent's spell destroys comes back", &[RAIN])
            .interaction(&[RAIN])
            .actions(&[
                THEM.casts(RAIN),
                THEM.targets(PLAINS),
                Resolve,
                ME.has(Zone::Graveyard, PLAINS, 1),
                stack(1),
                Resolve,
                ME.controls(PLAINS, 1),
                ME.has(Zone::Graveyard, PLAINS, 0),
            ]),
        against(
            "a land its controller sacrifices to an opponent's spell comes back",
            &[Card::Tremble],
        )
        .interaction(&[Card::Tremble])
        .actions(&[
            THEM.casts(Card::Tremble),
            Resolve,
            THEM.picks(MOUNTAIN),
            stack(1),
            Resolve,
            ME.controls(PLAINS, 1),
            THEM.controls(MOUNTAIN, 2),
        ]),
        Scenario::new("a land your own spell destroys stays in the graveyard")
            .interaction(&[RAIN])
            .battlefield(P0, &[GROUND, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[RAIN])
            .actions(&[
                ME.casts(RAIN),
                ME.targets(PLAINS),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, PLAINS, 1),
            ]),
        // No spell or ability causes a cost to be paid: Zuran Orb's ability has not resolved.
        Scenario::new("a land sacrificed to pay a cost stays in the graveyard")
            .interaction(&[Card::ZuranOrb])
            .battlefield(P0, &[GROUND, PLAINS, Card::ZuranOrb])
            .actions(&[
                ME.activates(Card::ZuranOrb, 0),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, PLAINS, 1),
                ME.life(22),
            ]),
        // The state-based action destroys the land, not Lightning Bolt.
        against(
            "a land creature that an opponent's spell deals lethal damage stays in the graveyard",
            &[BOLT],
        )
        .interaction(&[BOLT, FACTORY])
        .battlefield(P0, &[GROUND, FACTORY, PLAINS])
        .actions(&[
            THEM.passes(),
            ME.activates(FACTORY, 1),
            Resolve,
            THEM.casts(BOLT),
            THEM.targets(FACTORY),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, FACTORY, 1),
        ]),
        // "Your graveyard" is the owner's: the land that P1 took and then destroyed is P0's.
        against(
            "a land you own comes back after an opponent destroys it under their own control",
            &[Card::Conquer, RAIN],
        )
        .interaction(&[Card::Conquer, RAIN])
        .battlefield(
            P1,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .actions(&[
            THEM.casts(Card::Conquer),
            THEM.targets(PLAINS),
            Resolve,
            THEM.controls(PLAINS, 1),
            THEM.casts(RAIN),
            THEM.targets(PLAINS),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(PLAINS, 1),
        ]),
        // A payment made while the spell resolves is caused by it too.
        against(
            "a land an opponent sacrifices as their spell resolves comes back to its owner",
            &[Card::Conquer, Card::HighwayRobbery],
        )
        .interaction(&[Card::Conquer, Card::HighwayRobbery])
        .battlefield(P1, &[MOUNTAIN; 7])
        .library(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            THEM.casts(Card::Conquer),
            THEM.targets(PLAINS),
            Resolve,
            THEM.casts(Card::HighwayRobbery),
            Resolve,
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            THEM.picks(PLAINS),
            stack(1),
            Resolve,
            ME.controls(PLAINS, 1),
        ]),
        against(
            "a land that leaves the graveyard in response does not come back",
            &[RAIN],
        )
        .interaction(&[RAIN, Card::TormodsCrypt])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, Card::TormodsCrypt])
        .actions(&[
            THEM.casts(RAIN),
            THEM.targets(PLAINS),
            Resolve,
            THEM.activates(Card::TormodsCrypt, 0),
            THEM.targets_player(ME),
            Resolve,
            ME.has(Zone::Exile, PLAINS, 1),
            Resolve,
            ME.controls(PLAINS, 0),
            ME.has(Zone::Exile, PLAINS, 1),
        ]),
        against(
            "a destroyed land that is exiled instead does not trigger it",
            &[RAIN],
        )
        .interaction(&[RAIN, Card::RestInPeace])
        .battlefield(P0, &[GROUND, PLAINS, Card::RestInPeace])
        .actions(&[
            THEM.casts(RAIN),
            THEM.targets(PLAINS),
            Resolve,
            stack(0),
            ME.has(Zone::Exile, PLAINS, 1),
        ]),
        against("of two of them only the first returns the land", &[RAIN])
            .interaction(&[RAIN])
            .battlefield(P0, &[GROUND, GROUND, PLAINS])
            .actions(&[
                THEM.casts(RAIN),
                THEM.targets(PLAINS),
                Resolve,
                stack(2),
                Resolve,
                ME.controls(PLAINS, 1),
                Resolve,
                ME.controls(PLAINS, 1),
            ]),
    ];
}
