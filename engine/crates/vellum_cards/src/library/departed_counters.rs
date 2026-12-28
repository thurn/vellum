//! What an ability does with the counters that a creature had as it died ([CR 603.10a]): "Some
//! zone-change triggers look back in time." How many there were bounds a target's mana value,
//! counts the cards exiled, or is what the creature's owner draws and each other player loses.
//!
//! [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

const GOAT: &str = names::OFT_NABBED_GOAT;
const COVENANT: &str = names::PUCAS_COVENANT;
const URCHIN: &str = names::SHADOW_URCHIN;
const REAPER: &str = names::THE_REAPER_KING_NO_MORE;
const BOLT: &str = names::LIGHTNING_BOLT;
const MURDER: &str = names::MURDER;
/// "Put a +1/+1 counter on target creature."
const GROWTH: &str = names::BATTLEGROWTH;
/// 1/1 with mana value 1.
const ELVES: &str = names::LLANOWAR_ELVES;
/// 2/2 with mana value 2.
const BEARS: &str = names::GRIZZLY_BEARS;
/// 3/3 with mana value 4.
const GIANT: &str = names::HILL_GIANT;
/// Mana value 5.
const ANGEL: &str = names::SERRA_ANGEL;
const BEAST: &str = "Beast Token";

/// P1 owns the Goat, which has a -1/-1 counter already.
const NABBED: Scenario = POD
    .interaction(&[ADELINE, URZA, REKI, MURDER])
    .library(P0, &[names::PLAINS; 8])
    .library(P1, &[names::ISLAND; 8])
    .library(P2, &[names::FOREST; 8])
    .permanents(
        P1,
        &[Permanent::new(GOAT).counters(CounterKind::MinusOne, 1)],
    );

/// The opponent who activates the ability draws, takes the Goat and puts the counter on it. Its
/// owner draws as it dies, whoever controlled it.
const TAKEN_AND_KILLED: &[Scenario] = &[
    NABBED
        .titled("Oft-Nabbed Goat dies under a thief and its owner draws for each counter")
        .battlefield(P0, &[names::SWAMP; 4])
        .hand(P0, &[MURDER])
        .actions(&[
            Player(P0).activates(GOAT, 0),
            Resolve,
            Player(P0).has(Zone::Hand, names::PLAINS, 1),
            Player(P0).controls(GOAT, 1),
            Player(P0).counters(GOAT, CounterKind::MinusOne, 2),
            Player(P0).casts(MURDER),
            Resolve,
            Resolve,
            Player(P1).has_cards(Zone::Hand, 2),
            Player(P1).life(40),
            Player(P0).life(38),
            Player(P2).life(38),
        ]),
    NABBED
        .titled("Oft-Nabbed Goat killed in response counts only the counter it had")
        .battlefield(P0, &[names::SWAMP, BEARS])
        .battlefield(P1, &[names::SWAMP; 3])
        .hand(P1, &[MURDER])
        .actions(&[
            Player(P0).activates(GOAT, 0),
            Player(P1).casts(MURDER),
            Player(P1).targets(GOAT),
            // Murder and the Goat's trigger, as nobody can act between them, and then the ability
            // of the Goat that has left.
            Resolve,
            Resolve,
            Player(P0).has_cards(Zone::Hand, 1),
            Player(P0).controls(GOAT, 0),
            Player(P0).life(39),
            Player(P1).has_cards(Zone::Hand, 1),
            Player(P1).has(Zone::Graveyard, GOAT, 1),
            Player(P1).life(40),
            Player(P2).life(39),
        ]),
];

/// Two counters reach a card with mana value 2 or less, so Serra Angel is no target. Neither is the
/// dead creature, which has mana value 2. Declining the return leaves it to be done later in the
/// turn.
const RETURNED: &[Scenario] = &[Scenario::new(
    "Puca's Covenant declined for one creature returns a card for the next and then no more",
)
.interaction(&[BOLT, ELVES, GIANT, ANGEL])
.battlefield(
    P0,
    &[COVENANT, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN],
)
.permanents(
    P0,
    &[
        Permanent::new(BEARS).counters(CounterKind::Charge, 2),
        Permanent::new(ELVES).counters(CounterKind::Charge, 1),
        Permanent::new(GIANT).counters(CounterKind::Charge, 1),
    ],
)
.hand(P0, &[BOLT, BOLT, BOLT])
.graveyard(P0, &[names::FOREST, ANGEL])
.actions(&[
    ME.casts(BOLT),
    ME.targets(BEARS),
    Resolve,
    Resolve,
    ME.no(),
    ME.has(Zone::Graveyard, names::FOREST, 1),
    ME.casts(BOLT),
    ME.targets(ELVES),
    Resolve,
    Resolve,
    ME.yes(),
    ME.has(Zone::Hand, names::FOREST, 1),
    ME.casts(BOLT),
    ME.targets(GIANT),
    Resolve,
    stack(0),
])];

const fn bolt_in_exile(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Exile,
        card: BOLT,
        available,
    })
}

/// Counters of two kinds are two counters. The cards may be played until this turn's end step
/// starts.
const EXILED: &[Scenario] =
    &[
        Scenario::new("Shadow Urchin exiles a card for each of two counters of different kinds")
            .interaction(&[BOLT, MURDER, GROWTH])
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(
                P0,
                &[
                    URCHIN,
                    names::FOREST,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .permanents(
                P0,
                &[Permanent::new(BEARS).counters(CounterKind::Charge, 1)],
            )
            .hand(P0, &[MURDER, GROWTH])
            .library(P0, &[names::MOUNTAIN, BOLT, names::ISLAND])
            .actions(&[
                ME.casts(GROWTH),
                ME.targets(BEARS),
                Resolve,
                ME.pt(BEARS, 3, 3),
                ME.casts(MURDER),
                ME.targets(BEARS),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Exile, 2),
                ME.plays(names::MOUNTAIN),
                bolt_in_exile(true),
                advance_to(1, TurnStep::End),
                bolt_in_exile(false),
            ]),
    ];

/// A token becomes no card, so there is nothing to put onto the battlefield and nothing is asked.
/// Nor can an instant card enter. The action is still to be done this turn.
const TAKEN: &[Scenario] = &[
    Scenario::new("The Reaper takes a creature card after a token with a -1/-1 counter died")
        .interaction(&[BOLT, GIANT, names::THRAGTUSK])
        .battlefield(P0, &[REAPER, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[BOLT, BOLT])
        // The card that makes the token a setup can name.
        .graveyard(P1, &[names::THRAGTUSK])
        .permanents(
            P1,
            &[
                Permanent::token(BEAST).counters(CounterKind::MinusOne, 1),
                Permanent::new(GIANT).counters(CounterKind::MinusOne, 1),
            ],
        )
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEAST),
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            ME.casts(BOLT),
            ME.targets(GIANT),
            Resolve,
            Resolve,
            ME.yes(),
            ME.controls(GIANT, 1),
            THEM.has(Zone::Graveyard, GIANT, 0),
        ]),
    Scenario::new("The Reaper is not offered an instant card that died as a face-down creature")
        .interaction(&[BOLT, GIANT, MURDER])
        .battlefield(P0, &[REAPER, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[BOLT, BOLT])
        .permanents(
            P1,
            &[
                Permanent::new(MURDER)
                    .manifested()
                    .counters(CounterKind::MinusOne, 1),
                Permanent::new(GIANT).counters(CounterKind::MinusOne, 1),
            ],
        )
        .actions(&[
            ME.casts(BOLT),
            ME.targets(MURDER),
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            THEM.has(Zone::Graveyard, MURDER, 1),
            ME.casts(BOLT),
            ME.targets(GIANT),
            Resolve,
            Resolve,
            ME.yes(),
            ME.controls(GIANT, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GOAT, TAKEN_AND_KILLED),
    (COVENANT, RETURNED),
    (URCHIN, EXILED),
    (REAPER, TAKEN),
];
