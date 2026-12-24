//! What filters, triggers and entries read: abilities of colorless spells and of other
//! permanents that trigger an additional time ([CR 603.2d]), the greatest mana value among the
//! creatures and planeswalkers of each opponent, where a permanent entered or was cast from, an
//! ability that triggers only twice each turn, dredge given to cards in a graveyard
//! ([CR 702.52a]), and counters and annihilator read from what is in exile and on the permanent.
//!
//! [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
//! [CR 702.52a]: https://yawgatog.com/resources/magic-rules/#R70252a

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Permanent, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ECHOES: &str = names::ECHOES_OF_ETERNITY;
const FLARE: &str = names::FLARE_OF_MALICE;
const LARVA: &str = names::GRIST_VORACIOUS_LARVA;
const SWARM: &str = names::GRIST_THE_PLAGUE_SWARM;
const NADU: &str = names::NADU_WINGED_WISDOM;
const NECROBLOOM: &str = names::THE_NECROBLOOM;
const ULAMOG: &str = names::ULAMOG_THE_DEFILER;

const FLESHRAKER: &str = names::GLARING_FLESHRAKER;
const MYCOSPAWN: &str = names::SOWING_MYCOSPAWN;
const WARDEN: &str = names::SOUL_WARDEN;
const REANIMATE: &str = names::REANIMATE;
const BOLT: &str = names::LIGHTNING_BOLT;
const SIX: &str = names::SIX;
const SHUKO: &str = names::SHUKO;
/// An instant to cast keeps player 0 holding priority, so that the stack can be counted.
const RITUAL: &str = names::DARK_RITUAL;
const DIVINATION: &str = names::DIVINATION;

const THOPTER: &str = props::COLORLESS_CREATURE.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const WATCHWOLF: &str = props::GREEN_WHITE_CREATURE.card;
const JACE: &str = props::PLANESWALKER.card;
const BLADE: &str = props::FLASH_CREATURE.card;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// "If a triggered ability of a colorless spell you control or another colorless permanent you
/// control triggers, that ability triggers an additional time."
const COLORLESS_AGAIN: &[Scenario] = &[
    Scenario::new("another colorless permanent's ability triggers twice and its own once")
        .interaction(&[RITUAL, FLESHRAKER])
        .battlefield(P0, &[SWAMP, ECHOES, FLESHRAKER])
        .hand(P0, &[RITUAL, THOPTER])
        .actions(&[
            ME.casts(THOPTER),
            Action::order_trigger(P0, ECHOES, 1),
            stack(4),
        ]),
    // See CR 112.1: "A spell is a card on the stack."
    Scenario::new("a colorless spell's own cast ability triggers twice")
        .interaction(&[RITUAL, MYCOSPAWN])
        .battlefield(P0, &[SWAMP, ECHOES, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[RITUAL, MYCOSPAWN])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(MYCOSPAWN),
            Action::order_trigger(P0, ECHOES, 1),
            stack(4),
            Resolve,
            ME.picks_up_to(ISLAND),
            ME.controls(ISLAND, 1),
            Resolve,
            ME.picks_up_to(ISLAND),
            ME.controls(ISLAND, 2),
            stack(2),
        ]),
    Scenario::new("two of them each have the other trigger an additional time")
        .interaction(&[RITUAL])
        .battlefield(P0, &[SWAMP, ECHOES, ECHOES])
        .hand(P0, &[RITUAL, THOPTER])
        .actions(&[
            ME.casts(THOPTER),
            Action::order_trigger(P0, ECHOES, 1),
            stack(5),
        ]),
    Scenario::new("a white permanent's ability triggers once")
        .interaction(&[RITUAL, WARDEN])
        .battlefield(P0, &[SWAMP, ECHOES, WARDEN])
        .hand(P0, &[RITUAL, THOPTER])
        .actions(&[
            ME.casts(THOPTER),
            stack(2),
            Resolve,
            // The copy becomes a token, which the Soul Warden sees enter.
            Resolve,
            stack(2),
            Resolve,
            ME.life(21),
        ]),
];

/// "Each opponent sacrifices a creature or planeswalker with the greatest mana value among
/// creatures and planeswalkers they control."
const GREATEST_MANA_VALUE: &[Scenario] = &[
    Scenario::new("a planeswalker with the greatest mana value is sacrificed")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[FLARE])
        .battlefield(P1, &[BEARS, JACE, THOPTER])
        .actions(&[
            ME.casts(FLARE),
            Resolve,
            THEM.controls(JACE, 0),
            THEM.controls(BEARS, 1),
            THEM.controls(THOPTER, 1),
        ]),
    Scenario::new("an opponent chooses among those tied for the greatest mana value")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[FLARE])
        .battlefield(P1, &[BEARS, WATCHWOLF, THOPTER])
        .actions(&[
            ME.casts(FLARE),
            Resolve,
            THEM.picks(WATCHWOLF),
            THEM.controls(WATCHWOLF, 0),
            THEM.controls(BEARS, 1),
            THEM.controls(THOPTER, 1),
        ]),
];

/// "Whenever Grist or another creature you control enters, if it entered from your graveyard or
/// you cast it from your graveyard, ..."
const FROM_YOUR_GRAVEYARD: &[Scenario] = &[
    Scenario::new("a creature put onto the battlefield from your graveyard is one")
        .interaction(&[REANIMATE])
        .battlefield(P0, &[LARVA, SWAMP, FOREST])
        .hand(P0, &[REANIMATE])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.casts(REANIMATE),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.controls(SWARM, 1),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("a creature cast from your graveyard is one")
        .interaction(&[SIX])
        .battlefield(P0, &[LARVA, SIX, FOREST, FOREST])
        .hand(P0, &[ISLAND])
        .graveyard(P0, &[BEARS])
        .actions(&[
            Action::Cast {
                player: P0,
                card: BEARS,
                face: vellum_card::FaceIx::FRONT,
                costs: vellum_card::Castings::NONE.with_retrace(),
            },
            Resolve,
            stack(1),
        ]),
    Scenario::new("a creature cast from your hand is not one")
        .battlefield(P0, &[LARVA, FOREST, FOREST])
        .hand(P0, &[BEARS])
        .actions(&[ME.casts(BEARS), Resolve, stack(0), ME.controls(BEARS, 1)]),
    Scenario::new("a creature from an opponent's graveyard is not one")
        .interaction(&[REANIMATE])
        .battlefield(P0, &[LARVA, SWAMP])
        .hand(P0, &[REANIMATE])
        .graveyard(P1, &[BEARS])
        .actions(&[
            ME.casts(REANIMATE),
            Resolve,
            stack(0),
            ME.controls(BEARS, 1),
        ]),
    // How the creature entered does not change once it has left (see CR 603.4).
    Scenario::new("the ability still resolves once the creature has died")
        .interaction(&[REANIMATE, BOLT])
        .battlefield(P0, &[LARVA, SWAMP, FOREST, MOUNTAIN])
        .hand(P0, &[REANIMATE, BOLT])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.casts(REANIMATE),
            Resolve,
            stack(1),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 0),
            Resolve,
            ME.yes(),
            ME.controls(SWARM, 1),
        ]),
];

/// "+1: Create a 1/1 black and green Insect creature token, then mill two cards. Put a deathtouch
/// counter on the token if a black card was milled this way."
const BLACK_CARD_MILLED: &[Scenario] = &[
    Scenario::new("a black card milled this way puts a deathtouch counter on the token")
        .permanents(P0, &[Permanent::new(LARVA).transformed()])
        .library(P0, &[BLADE, FOREST, FOREST])
        .actions(&[
            ME.activates(SWARM, 0),
            Resolve,
            ME.has_cards(Zone::Graveyard, 2),
            ME.counters("Insect Token", CounterKind::Deathtouch, 1),
        ]),
    Scenario::new("with no black card milled the token has no counter")
        .permanents(P0, &[Permanent::new(LARVA).transformed()])
        .library(P0, &[BEARS, FOREST, FOREST])
        .actions(&[
            ME.activates(SWARM, 0),
            Resolve,
            ME.has_cards(Zone::Graveyard, 2),
            ME.counters("Insect Token", CounterKind::Deathtouch, 0),
        ]),
];

/// "This ability triggers only twice each turn."
const TWICE_EACH_TURN: &[Scenario] = &[
    Scenario::new("the ability triggers for the first two times and not for the third")
        .interaction(&[RITUAL, SHUKO])
        .battlefield(P0, &[SWAMP, NADU, SHUKO])
        .hand(P0, &[RITUAL])
        .library(P0, &[FOREST, BEARS, ISLAND, ISLAND])
        .actions(&[
            ME.activates(SHUKO, 1),
            stack(2),
            Resolve,
            ME.controls(FOREST, 1),
            Resolve,
            ME.activates(SHUKO, 1),
            stack(2),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            Resolve,
            ME.activates(SHUKO, 1),
            stack(1),
        ]),
    Scenario::new("each creature's ability has a limit of its own")
        .interaction(&[RITUAL, SHUKO])
        .battlefield(P0, &[SWAMP, NADU, SHUKO, BEARS])
        .hand(P0, &[RITUAL])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(SHUKO, 1),
            ME.targets(NADU),
            Resolve,
            Resolve,
            ME.activates(SHUKO, 1),
            ME.targets(NADU),
            Resolve,
            Resolve,
            ME.activates(SHUKO, 1),
            ME.targets(BEARS),
            stack(2),
        ]),
    // An additional time counts toward the two.
    Scenario::new("an ability that triggers an additional time has then triggered twice")
        .interaction(&[RITUAL, SHUKO, ECHOES])
        .battlefield(P0, &[SWAMP, NADU, SHUKO, ECHOES, THOPTER])
        .hand(P0, &[RITUAL])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(SHUKO, 1),
            ME.targets(THOPTER),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.activates(SHUKO, 1),
            ME.targets(THOPTER),
            stack(1),
        ]),
];

/// "Land cards in your graveyard have dredge 2."
const LANDS_HAVE_DREDGE: &[Scenario] = &[
    Scenario::new("a land card is returned instead of one of two draws")
        .interaction(&[DIVINATION])
        .battlefield(P0, &[NECROBLOOM, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[DIVINATION])
        .graveyard(P0, &[FOREST, BEARS])
        .library(P0, &[WATCHWOLF, THOPTER, PLAINS, ISLAND, ISLAND])
        .actions(&[
            ME.casts(DIVINATION),
            Resolve,
            ME.picks_up_to(FOREST),
            ME.has(Zone::Hand, FOREST, 1),
            ME.has(Zone::Hand, PLAINS, 1),
            ME.has(Zone::Graveyard, WATCHWOLF, 1),
            ME.has(Zone::Graveyard, THOPTER, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("a library of one card is too small to dredge")
        .interaction(&[names::THINK_TWICE])
        .battlefield(P0, &[NECROBLOOM, ISLAND, ISLAND])
        .hand(P0, &[names::THINK_TWICE])
        .graveyard(P0, &[FOREST])
        .library(P0, &[PLAINS])
        .actions(&[
            ME.casts(names::THINK_TWICE),
            Resolve,
            ME.has(Zone::Graveyard, FOREST, 1),
        ]),
];

/// "When you cast this spell, target opponent exiles the top half of their library, rounded up."
/// and "enters with a number of +1/+1 counters on it equal to the greatest mana value among cards
/// in exile".
const GREATEST_IN_EXILE: &[Scenario] = &[
    Scenario::new("the greatest mana value among the exiled cards is the number of counters")
        .battlefield(P0, &[ISLAND; 10])
        .hand(P0, &[ULAMOG])
        .library(P1, &[BEARS, JACE, FOREST, ISLAND, ISLAND])
        .actions(&[
            ME.casts(ULAMOG),
            Resolve,
            THEM.has_cards(Zone::Exile, 3),
            Resolve,
            ME.counters(ULAMOG, CounterKind::PlusOne, 4),
        ]),
    Scenario::new("with no card in exile it enters with no counters")
        .interaction(&[REANIMATE])
        .battlefield(P0, &[SWAMP])
        .life(P0, 20)
        .hand(P0, &[REANIMATE])
        .graveyard(P0, &[ULAMOG])
        .actions(&[
            ME.casts(REANIMATE),
            Resolve,
            ME.controls(ULAMOG, 1),
            ME.counters(ULAMOG, CounterKind::PlusOne, 0),
        ]),
];

/// "Ulamog has annihilator X, where X is the number of +1/+1 counters on it."
const ANNIHILATOR_X: &[Scenario] =
    &[
        Scenario::new("two counters have the defending player sacrifice two permanents")
            .permanents(
                P0,
                &[Permanent::new(ULAMOG).counters(CounterKind::PlusOne, 2)],
            )
            .battlefield(P1, &[FOREST, ISLAND, SWAMP])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ULAMOG),
                Resolve,
                THEM.picks(FOREST),
                THEM.picks(ISLAND),
                THEM.controls(FOREST, 0),
                THEM.controls(ISLAND, 0),
                THEM.controls(SWAMP, 1),
            ]),
    ];

/// The scenarios by the card that has the effect ([`super::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ECHOES, COLORLESS_AGAIN),
    (FLARE, GREATEST_MANA_VALUE),
    (LARVA, FROM_YOUR_GRAVEYARD),
    (LARVA, BLACK_CARD_MILLED),
    (NADU, TWICE_EACH_TURN),
    (NECROBLOOM, LANDS_HAVE_DREDGE),
    (ULAMOG, GREATEST_IN_EXILE),
    (ULAMOG, ANNIHILATOR_X),
];
