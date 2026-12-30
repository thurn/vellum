//! What proliferating makes trigger ([`vellum_card::Act::Proliferates`]) and what replaces it
//! ([`vellum_card::Replaced::Proliferate`]), counters put on any permanent or player
//! ([`vellum_card::TriggerEvent::CountersPutAnywhere`]), counters removed from permanents this turn
//! ([`vellum_card::Tally::CountersRemoved`]) and a cost that removes counters from among other
//! permanents ([CR 701.34a]): "To proliferate means to choose any number of permanents and/or
//! players that have a counter, then give each one additional counter of each kind that permanent
//! or player already has."
//!
//! [CR 701.34a]: https://yawgatog.com/resources/magic-rules/#R70134a

use vellum_engine::state::CounterKind::{Indestructible, Oil, PlusOne, Poison};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Counters, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ASPIRANT: &str = names::SCHEMING_ASPIRANT;
const CHORUS: &str = names::CRAWLING_CHORUS;
const EZURI: &str = names::EZURI_STALKER_OF_SPHERES;
const GROWTH: &str = names::BATTLEGROWTH;
const HYBRID: &str = names::VOIDWING_HYBRID;
const MURDER: &str = names::MURDER;
const PLUNDERER: &str = names::SKYSHIP_PLUNDERER;
const PROGRESS: &str = names::STEADY_PROGRESS;
const RESERVOIR: &str = names::CHURNING_RESERVOIR;
const SEER: &str = names::GLISTENER_SEER;
const SYPHONER: &str = names::PESTILENT_SYPHONER;
const TEKUTHAL: &str = names::TEKUTHAL_INQUIRY_DOMINUS;
const VENSER: &str = names::VENSER_CORPSE_PUPPET;
const WILL: &str = names::ALL_WILL_BE_ONE;

const CREATURE: &str = props::GREEN_CREATURE.card;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const GOBLIN: &str = "Phyrexian Goblin Token";
const SENTINEL: &str = "The Hollow Sentinel";

/// `ME` chooses the mode printed at `index`, counted from 0.
const fn mode(index: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: index })
}

/// "Whenever you proliferate, each opponent loses 2 life and you gain 2 life."
const PROLIFERATES: &[Scenario] = &[
    // "Any number" may be none, and the player has proliferated all the same.
    Scenario::new("Scheming Aspirant triggers though nothing has a counter")
        .interaction(&[PROGRESS])
        .battlefield(P0, &[ASPIRANT, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[PROGRESS])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(PROGRESS),
            Resolve,
            stack(1),
            Resolve,
            THEM.life(18),
            ME.life(22),
        ]),
    Scenario::new("Scheming Aspirant does not trigger as an opponent proliferates")
        .interaction(&[PROGRESS])
        .battlefield(P0, &[ASPIRANT])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P1, &[PROGRESS])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[THEM.casts(PROGRESS), stack(0), THEM.life(20), ME.life(20)]),
];

/// "When Ezuri enters, you may pay {3}. If you do, proliferate twice. Whenever you proliferate,
/// draw a card."
const TWICE: &[Scenario] = &[
    Scenario::new("Ezuri proliferates twice and draws a card for each")
        .permanents(
            P0,
            &[
                Permanent::new(CREATURE).counters(PlusOne, 1),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .hand(P0, &[EZURI])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.casts(EZURI),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks_up_to(CREATURE),
            ME.picks_up_to(CREATURE),
            ME.counters(CREATURE, PlusOne, 3),
            stack(2),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, SWAMP, 2),
        ]),
];

/// "If you would proliferate, proliferate twice instead."
const INSTEAD: &[Scenario] = &[
    Scenario::new("Tekuthal has its controller proliferate twice, each with its own choice")
        .interaction(&[PROGRESS, ASPIRANT])
        .permanents(
            P0,
            &[
                Permanent::new(TEKUTHAL),
                Permanent::new(ASPIRANT),
                Permanent::new(CREATURE).counters(PlusOne, 1),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .hand(P0, &[PROGRESS])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(PROGRESS),
            Resolve,
            ME.picks_up_to(CREATURE),
            ME.done_picking(),
            ME.counters(CREATURE, PlusOne, 2),
            stack(2),
            Resolve,
            Resolve,
            THEM.life(16),
            ME.life(24),
        ]),
    Scenario::new("Tekuthal does nothing as an opponent proliferates")
        .interaction(&[PROGRESS])
        .permanents(P0, &[Permanent::new(TEKUTHAL)])
        .permanents(
            P1,
            &[
                Permanent::new(CREATURE).counters(PlusOne, 1),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .hand(P1, &[PROGRESS])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            THEM.casts(PROGRESS),
            THEM.picks_up_to(CREATURE),
            stack(0),
            THEM.counters(CREATURE, PlusOne, 2),
        ]),
];

/// "Remove three counters from among other artifacts, creatures, and planeswalkers you control".
const FROM_OTHERS: &[Scenario] = &[
    Scenario::new("Tekuthal's cost takes no counter from Tekuthal")
        .permanents(
            P0,
            &[
                Permanent::new(TEKUTHAL).counters(PlusOne, 3),
                Permanent::new(CREATURE).counters(PlusOne, 2),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        // A land to play, so that its player has priority with nothing else to do.
        .hand(P0, &[SWAMP])
        .actions(&[ME.can_activate(TEKUTHAL, false)]),
    Scenario::new("Tekuthal gets an indestructible counter for three counters of another creature")
        .permanents(
            P0,
            &[
                Permanent::new(TEKUTHAL),
                Permanent::new(CREATURE).counters(PlusOne, 3),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .actions(&[
            ME.activates(TEKUTHAL, 1),
            // Neither Phyrexian symbol is paid with life.
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.counters(CREATURE, PlusOne, 0),
            stack(1),
            Resolve,
            ME.counters(TEKUTHAL, Indestructible, 1),
            ME.counters(CREATURE, PlusOne, 0),
        ]),
];

/// "Whenever you proliferate, choose one —".
const PUPPET: &[Scenario] =
    &[
        Scenario::new("Venser creates no second Hollow Sentinel while you control one")
            .interaction(&[PROGRESS])
            .battlefield(
                P0,
                &[VENSER, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
            )
            .hand(P0, &[PROGRESS, PROGRESS])
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .actions(&[
                ME.casts(PROGRESS),
                Resolve,
                Resolve,
                ME.controls(SENTINEL, 1),
                ME.casts(PROGRESS),
                Resolve,
                mode(0),
                Resolve,
                ME.controls(SENTINEL, 1),
            ]),
    ];

/// "When you proliferate, return this card from your graveyard to your hand."
const FROM_GRAVEYARD: &[Scenario] = &[
    Scenario::new("Voidwing Hybrid returns from the graveyard as its owner proliferates")
        .interaction(&[PROGRESS])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[HYBRID])
        .hand(P0, &[PROGRESS])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(PROGRESS),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Hand, HYBRID, 1),
            ME.has(Zone::Graveyard, HYBRID, 0),
        ]),
    Scenario::new("Voidwing Hybrid on the battlefield does not trigger")
        .interaction(&[PROGRESS])
        .battlefield(P0, &[HYBRID, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[PROGRESS])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(PROGRESS),
            Resolve,
            stack(0),
            ME.controls(HYBRID, 1),
        ]),
];

/// "Whenever you put one or more counters on a permanent or player, this enchantment deals that
/// much damage to target opponent, creature an opponent controls, or planeswalker an opponent
/// controls."
const ANYWHERE: &[Scenario] = &[
    Scenario::new("All Will Be One deals 3 for the counters a creature enters with")
        .interaction(&[SEER])
        .battlefield(P0, &[WILL, ISLAND])
        .battlefield(P1, &[CREATURE])
        .hand(P0, &[SEER])
        .actions(&[
            ME.casts(SEER),
            Resolve,
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("All Will Be One deals 1 to an opponent's creature for a counter on another")
        .interaction(&[GROWTH, CHORUS])
        .battlefield(P0, &[WILL, CREATURE, FOREST])
        .battlefield(P1, &[CHORUS])
        .hand(P0, &[GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(CREATURE),
            Resolve,
            ME.targets(CHORUS),
            Resolve,
            THEM.has(Zone::Graveyard, CHORUS, 1),
            THEM.life(20),
        ]),
    Scenario::new("All Will Be One does not trigger for counters an opponent puts")
        .interaction(&[GROWTH])
        .battlefield(P0, &[WILL, CREATURE])
        .battlefield(P1, &[FOREST])
        .hand(P1, &[GROWTH])
        .actions(&[
            THEM.casts(GROWTH),
            ME.counters(CREATURE, PlusOne, 1),
            stack(0),
        ]),
    // The ruling: "If more than one creature with toxic deals combat damage to a player at the
    // same time, those counters are placed as a single event, and the ability triggers one time."
    Scenario::new("All Will Be One triggers once for the toxic of two creatures")
        .interaction(&[CHORUS, SYPHONER])
        .battlefield(P0, &[WILL, CHORUS, SYPHONER])
        .library(P0, &[ISLAND])
        .library(P1, &[ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Action::pass(P0),
            Action::choose(P0, DecisionKind::Attacker, CHORUS),
            Action::choose(P0, DecisionKind::Attacker, SYPHONER),
            advance_to(1, TurnStep::CombatDamage),
            THEM.player_counters(Poison, 2),
            stack(1),
            Resolve,
            THEM.life(16),
        ]),
    Scenario::new("All Will Be One triggers for each permanent and player proliferated")
        .interaction(&[PROGRESS])
        .permanents(
            P0,
            &[
                Permanent::new(WILL),
                Permanent::new(CREATURE).counters(PlusOne, 1),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .player_counters(
            P1,
            &[Counters {
                kind: Poison,
                count: 1,
            }],
        )
        .hand(P0, &[PROGRESS])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(PROGRESS),
            Resolve,
            ME.answers(DecisionKind::ChooseUpTo, Pick::Player { player: P1 }),
            ME.picks_up_to(CREATURE),
            ME.chooses(DecisionKind::TriggerOrder, WILL),
            Resolve,
            Resolve,
            THEM.player_counters(Poison, 2),
            THEM.life(18),
        ]),
];

/// "Activate only if an oil counter was removed from a permanent you controlled this turn or a
/// permanent with an oil counter on it was put into a graveyard this turn."
const REMOVED: &[Scenario] = &[
    Scenario::new("Churning Reservoir makes a Goblin after an oil counter was removed")
        .interaction(&[SEER])
        .permanents(
            P0,
            &[
                Permanent::new(RESERVOIR),
                Permanent::new(SEER).counters(Oil, 2),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.can_activate(RESERVOIR, false),
            ME.activates(SEER, 1),
            ME.can_activate(RESERVOIR, true),
            ME.activates(RESERVOIR, 1),
            Resolve,
            ME.controls(GOBLIN, 1),
        ]),
    Scenario::new("Churning Reservoir sees an opponent's permanent with an oil counter die")
        .interaction(&[SEER, MURDER])
        .permanents(
            P0,
            &[
                Permanent::new(RESERVOIR),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
            ],
        )
        .permanents(P1, &[Permanent::new(SEER).counters(Oil, 1)])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.can_activate(RESERVOIR, false),
            ME.casts(MURDER),
            Resolve,
            THEM.has(Zone::Graveyard, SEER, 1),
            ME.can_activate(RESERVOIR, true),
        ]),
    Scenario::new("Churning Reservoir does not count an oil counter an opponent removed")
        .interaction(&[SEER])
        .battlefield(P0, &[RESERVOIR, ISLAND, ISLAND])
        // A land to play, so that its player has priority with nothing else to do.
        .hand(P0, &[SWAMP])
        .permanents(P1, &[Permanent::new(SEER).counters(Oil, 2)])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.passes(),
            THEM.activates(SEER, 1),
            THEM.done_picking(),
            THEM.counters(SEER, Oil, 1),
            ME.can_activate(RESERVOIR, false),
        ]),
    Scenario::new("Churning Reservoir does not count a creature that died without oil")
        .interaction(&[MURDER])
        .battlefield(P0, &[RESERVOIR, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[CREATURE])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.casts(MURDER),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
            ME.can_activate(RESERVOIR, false),
        ]),
];

/// `CounterChoice::AddEachCounterKind` adds one counter per existing kind without proliferating,
/// so Tekuthal does not double it.
const NOT_PROLIFERATE: &[Scenario] =
    &[
        Scenario::new("Skyship Plunderer does not trigger or double as proliferate")
            .interaction(&[TEKUTHAL])
            .permanents(
                P0,
                &[
                    Permanent::new(PLUNDERER),
                    Permanent::new(TEKUTHAL),
                    Permanent::new(CREATURE).counters(PlusOne, 1),
                ],
            )
            .actions(&[
                ME.attacks_with(PLUNDERER),
                ME.done_attacking(),
                ME.targets(CREATURE),
                Resolve,
                ME.counters(CREATURE, PlusOne, 2),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ASPIRANT, PROLIFERATES),
    (EZURI, TWICE),
    (TEKUTHAL, INSTEAD),
    (TEKUTHAL, FROM_OTHERS),
    (VENSER, PUPPET),
    (HYBRID, FROM_GRAVEYARD),
    (WILL, ANYWHERE),
    (RESERVOIR, REMOVED),
    (PLUNDERER, NOT_PROLIFERATE),
];
