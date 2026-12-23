//! Triggers about graveyards, counters and spells: "one or more cards leave your graveyard", "the
//! first time counters have been put on that creature this turn", "a creature spell you control
//! becomes the target" and "when it dies under your control this turn", with the count of the
//! cards that left a graveyard this turn.

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props, tokens};

const GOLDKEEPER: &str = names::KHERU_GOLDKEEPER;
const HUNTER: &str = names::ATTUNED_HUNTER;
const ANCHOR: &str = names::ESSENCE_ANCHOR;
const SUCCESSOR: &str = names::STALWART_SUCCESSOR;
const SURRAK: &str = names::SURRAK_ELUSIVE_HUNTER;
const MEASURES: &str = names::DESPERATE_MEASURES;
const CRYPT: &str = names::TORMODS_CRYPT;
const GROWTH: &str = names::BATTLEGROWTH;
const WORKER: &str = names::ARCBOUND_WORKER;
const BEAR: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const COUNTER: &str = props::INSTANT.card;
const ZOMBIE_DRUID: &str = "Zombie Druid Token";
const PLUS: CounterKind = CounterKind::PlusOne;

/// Three cards that leave at once trigger "whenever one or more cards leave your graveyard" once
/// ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs." On the
/// other player's turn they don't trigger it.
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
const CARDS_LEAVE_TOGETHER: &[Scenario] = &[
    Scenario::new("Three cards that leave your graveyard at once make one Treasure")
        .interaction(&[CRYPT])
        .battlefield(P0, &[GOLDKEEPER, CRYPT])
        .graveyard(P0, &[names::ISLAND, names::SWAMP, names::FOREST])
        .actions(&[
            ME.activates(CRYPT, 0),
            ME.targets_player(ME),
            Resolve,
            // The Crypt, sacrificed to pay for its ability, is in the graveyard too.
            ME.has_cards(Zone::Exile, 4),
            stack(1),
            Resolve,
            ME.controls(tokens::TREASURE_TOKEN, 1),
        ]),
    Scenario::new("Cards that leave your graveyard on the other player's turn make no Treasure")
        .interaction(&[CRYPT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[GOLDKEEPER])
        .graveyard(P0, &[names::ISLAND, names::SWAMP])
        .battlefield(P1, &[CRYPT])
        .actions(&[
            THEM.activates(CRYPT, 0),
            THEM.targets_player(ME),
            Resolve,
            ME.has_cards(Zone::Exile, 2),
            stack(0),
            ME.controls(tokens::TREASURE_TOKEN, 0),
        ]),
];

/// A renew ability exiles its card as a cost, so the card leaves the graveyard before the ability
/// resolves, and the trigger resolves first.
const EXILED_AS_A_COST: &[Scenario] =
    &[
        Scenario::new("Attuned Hunter grows before the renew ability that exiled a card resolves")
            .interaction(&[GOLDKEEPER])
            .battlefield(
                P0,
                &[
                    HUNTER,
                    ELK,
                    names::SWAMP,
                    names::FOREST,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .graveyard(P0, &[GOLDKEEPER])
            .actions(&[
                ME.activates(GOLDKEEPER, 1),
                ME.targets(ELK),
                ME.has(Zone::Exile, GOLDKEEPER, 1),
                stack(2),
                Resolve,
                ME.counters(HUNTER, PLUS, 1),
                ME.counters(ELK, PLUS, 0),
                Resolve,
                ME.counters(ELK, PLUS, 2),
                ME.counters(ELK, CounterKind::Flying, 1),
            ]),
    ];

/// "Activate ... only if a card left your graveyard this turn": a card that left another
/// player's graveyard does not count. The artifact is cast in the main phase because `XMage` would
/// ask for its surveil at the upkeep before.
const LEFT_THIS_TURN: &[Scenario] = &[
    Scenario::new("Essence Anchor makes a token once a card has left your graveyard")
        .interaction(&[CRYPT])
        .battlefield(P0, &[CRYPT, names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P0, &[ANCHOR])
        .graveyard(P0, &[names::SWAMP])
        .actions(&[
            ME.casts(ANCHOR),
            Resolve,
            ME.can_activate(ANCHOR, false),
            ME.activates(CRYPT, 0),
            ME.targets_player(ME),
            Resolve,
            ME.can_activate(ANCHOR, true),
            ME.activates(ANCHOR, 1),
            Resolve,
            ME.controls(ZOMBIE_DRUID, 1),
        ]),
    Scenario::new("Essence Anchor does not count a card that left another graveyard")
        .interaction(&[CRYPT])
        .battlefield(P0, &[CRYPT, names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P0, &[ANCHOR])
        .graveyard(P1, &[names::SWAMP])
        .actions(&[
            ME.casts(ANCHOR),
            Resolve,
            ME.activates(CRYPT, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Exile, names::SWAMP, 1),
            ME.can_activate(ANCHOR, false),
        ]),
];

/// "If it's the first time counters have been put on that creature this turn". The counter the
/// ability puts is the second time, so it ends there. Two of the card trigger on the same first
/// time and both resolve, though the first one's counter comes before the second resolves.
const FIRST_COUNTERS: &[Scenario] = &[
    Scenario::new("Stalwart Successor adds a counter the first time each turn only")
        .interaction(&[GROWTH])
        .battlefield(P0, &[SUCCESSOR, ELK, names::FOREST, names::FOREST])
        .hand(P0, &[GROWTH, GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(ELK),
            Resolve,
            ME.counters(ELK, PLUS, 1),
            stack(1),
            Resolve,
            ME.counters(ELK, PLUS, 2),
            stack(0),
            ME.casts(GROWTH),
            ME.targets(ELK),
            Resolve,
            ME.counters(ELK, PLUS, 3),
            stack(0),
        ]),
    Scenario::new("Two Stalwart Successors each add a counter for the same first time")
        .interaction(&[GROWTH])
        .battlefield(P0, &[SUCCESSOR, SUCCESSOR, ELK, names::FOREST])
        .hand(P0, &[GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(ELK),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.counters(ELK, PLUS, 3),
            stack(0),
        ]),
    Scenario::new("Stalwart Successor counts from the start of each turn")
        .interaction(&[GROWTH])
        .battlefield(P0, &[SUCCESSOR, ELK, names::FOREST])
        .hand(P0, &[GROWTH, GROWTH])
        .library(P1, &[names::ISLAND; 2])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(ELK),
            Resolve,
            Resolve,
            ME.counters(ELK, PLUS, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(GROWTH),
            ME.targets(ELK),
            Resolve,
            stack(1),
            Resolve,
            ME.counters(ELK, PLUS, 4),
        ]),
    Scenario::new("Counters a creature enters with are the first time")
        .interaction(&[WORKER, GROWTH])
        .battlefield(P0, &[SUCCESSOR, names::ISLAND, names::FOREST])
        .hand(P0, &[WORKER, GROWTH])
        .actions(&[
            ME.casts(WORKER),
            Resolve,
            stack(1),
            Resolve,
            ME.counters(WORKER, PLUS, 2),
            ME.casts(GROWTH),
            ME.targets(WORKER),
            Resolve,
            stack(0),
            ME.counters(WORKER, PLUS, 3),
        ]),
];

/// "A creature you control or a creature spell you control": each target of one spell triggers the
/// ability, a creature spell on the stack is one, and a noncreature spell is not.
const SPELL_BECOMES_A_TARGET: &[Scenario] = &[
    Scenario::new("Surrak, Elusive Hunter draws as your creature spell is targeted")
        .battlefield(
            P0,
            &[
                SURRAK,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        // The second card is a spell its caster could cast over the trigger, so the trigger
        // waits on the stack.
        .hand(P0, &[ELK, COUNTER])
        .library(P0, &[names::SWAMP; 3])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(ELK),
            ME.passes(),
            THEM.casts(COUNTER),
            stack(3),
            Resolve,
            ME.has(Zone::Hand, names::SWAMP, 1),
            stack(2),
            Resolve,
            ME.has(Zone::Graveyard, ELK, 1),
        ]),
    Scenario::new("Surrak, Elusive Hunter does not draw as your noncreature spell is targeted")
        .battlefield(P0, &[SURRAK, names::PLAINS])
        .hand(P0, &[props::ARTIFACT.card])
        .library(P0, &[names::SWAMP; 3])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(props::ARTIFACT.card),
            THEM.casts(COUNTER),
            ME.has(Zone::Graveyard, props::ARTIFACT.card, 1),
            ME.has(Zone::Hand, names::SWAMP, 0),
        ]),
    Scenario::new("Surrak, Elusive Hunter draws once for each creature one spell targets")
        .interaction(&[names::FROST_BREATH])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SURRAK, ELK])
        .library(P0, &[names::SWAMP; 4])
        .battlefield(P1, &[names::ISLAND; 3])
        .hand(P1, &[names::FROST_BREATH])
        .actions(&[
            THEM.casts(names::FROST_BREATH),
            THEM.target_count(2),
            THEM.targets(SURRAK),
            ME.chooses(DecisionKind::TriggerOrder, SURRAK),
            stack(3),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, names::SWAMP, 2),
        ]),
];

/// "When it dies under your control this turn": who controls the creature as it dies, not as the
/// ability was made, decides.
const DIES_UNDER_YOUR_CONTROL: &[Scenario] = &[
    Scenario::new("Desperate Measures draws two cards as your creature dies")
        .battlefield(P0, &[ELK, names::SWAMP])
        .hand(P0, &[MEASURES])
        .library(P0, &[names::ISLAND; 4])
        .actions(&[
            ME.casts(MEASURES),
            Resolve,
            ME.has(Zone::Graveyard, ELK, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 2),
        ]),
    Scenario::new("Desperate Measures draws nothing as an opponent's creature dies")
        .battlefield(P0, &[names::SWAMP])
        .hand(P0, &[MEASURES])
        .library(P0, &[names::ISLAND; 4])
        .battlefield(P1, &[ELK])
        .actions(&[
            ME.casts(MEASURES),
            Resolve,
            THEM.has(Zone::Graveyard, ELK, 1),
            stack(0),
            ME.has(Zone::Hand, names::ISLAND, 0),
        ]),
    Scenario::new("Desperate Measures draws for a creature you gained control of since")
        .interaction(&[names::TRAITOROUS_INSTINCT, names::LIGHTNING_BOLT])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(
            P0,
            &[MEASURES, names::TRAITOROUS_INSTINCT, names::LIGHTNING_BOLT],
        )
        .library(P0, &[names::ISLAND; 4])
        .battlefield(P1, &[BEAR])
        .actions(&[
            ME.casts(MEASURES),
            Resolve,
            ME.casts(names::TRAITOROUS_INSTINCT),
            Resolve,
            ME.controls(BEAR, 1),
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(BEAR),
            Resolve,
            THEM.has(Zone::Graveyard, BEAR, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GOLDKEEPER, CARDS_LEAVE_TOGETHER),
    (HUNTER, EXILED_AS_A_COST),
    (ANCHOR, LEFT_THIS_TURN),
    (SUCCESSOR, FIRST_COUNTERS),
    (SURRAK, SPELL_BECOMES_A_TARGET),
    (MEASURES, DIES_UNDER_YOUR_CONTROL),
];
