//! What a creature was as it died, and what an object did earlier in the turn: a card "put there
//! this turn" ([`vellum_card::Filter::PutIntoGraveyardThisTurn`]), "if it wasn't a Demon", "if it
//! was attacking", "with one fewer revival counter on it", a creature "dealt damage by this
//! creature this turn" ([`vellum_card::Filter::DealtDamageByThisThisTurn`]) and a player "dealt
//! combat damage by this creature this turn"
//! ([`vellum_card::Players::DealtCombatDamageByThisThisTurn`]).

use vellum_card::{CounterKind, Subtype};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const HARVESTER: &str = names::ABYSSAL_HARVESTER;
const VESSEL: &str = names::INFERNAL_VESSEL;
const GARNA: &str = names::GARNA_BLOODFIST_OF_KELD;
const FAMILIAR: &str = names::NINE_LIVES_FAMILIAR;
const OOZE: &str = names::PREDATOR_OOZE;
const HELLKITE: &str = names::STEEL_HELLKITE;
const REENACT: &str = names::REENACT_THE_CRIME;

/// A 2/1 Elk with mana value 2.
const ELK: &str = props::VANILLA.card;
/// A 2/2 Bear with mana value 2.
const BEAR: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const MOUNTAIN: &str = names::MOUNTAIN;

/// The first two scenarios of the Harvester: a card that died this turn is the one legal target,
/// and the second activation exiles the token the first one made.
pub const PUT_THERE_THIS_TURN: &[Scenario] = &[
    Scenario::new("Abyssal Harvester copies the creature card put into a graveyard this turn")
        .interaction(&[BOLT])
        .hand(P0, &[BOLT])
        .battlefield(P0, &[HARVESTER, MOUNTAIN])
        .battlefield(P1, &[ELK])
        .graveyard(P1, &[BEAR])
        .actions(&[
            ME.can_activate(HARVESTER, false),
            ME.casts(BOLT),
            ME.targets(ELK),
            Resolve,
            ME.can_activate(HARVESTER, true),
            ME.activates(HARVESTER, 0),
            Resolve,
            THEM.has(Zone::Exile, ELK, 1),
            THEM.has(Zone::Graveyard, BEAR, 1),
            ME.controls(ELK, 1),
            ME.has_subtype(ELK, Subtype::Nightmare, true),
            ME.has_subtype(ELK, Subtype::Elk, true),
        ]),
    Scenario::new("a second Abyssal Harvester exiles the first one's Nightmare token")
        .interaction(&[BOLT])
        .hand(P0, &[BOLT, BOLT])
        .battlefield(P0, &[HARVESTER, HARVESTER, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ELK, BEAR])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(ELK),
            Resolve,
            ME.activates(HARVESTER, 0),
            Resolve,
            ME.controls(ELK, 1),
            ME.casts(BOLT),
            ME.targets(BEAR),
            Resolve,
            ME.activates(HARVESTER, 0),
            Resolve,
            ME.controls(ELK, 0),
            ME.controls(BEAR, 1),
        ]),
    Scenario::new("a creature card put into a graveyard on an earlier turn is no target")
        .interaction(&[BOLT])
        .hand(P0, &[BOLT])
        .battlefield(P0, &[HARVESTER, MOUNTAIN])
        .battlefield(P1, &[ELK])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .library(P1, &[MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(ELK),
            Resolve,
            ME.can_activate(HARVESTER, true),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::Upkeep),
            ME.can_activate(HARVESTER, false),
        ]),
];

/// The Vessel returns once: it is a Demon from then on.
pub const NOT_A_DEMON: &[Scenario] =
    &[
        Scenario::new("Infernal Vessel returns as a Demon and does not return again")
            .interaction(&[BOLT])
            .hand(P0, &[BOLT, BOLT])
            .battlefield(P0, &[VESSEL, MOUNTAIN, MOUNTAIN])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(VESSEL),
                Resolve,
                stack(1),
                Resolve,
                ME.counters(VESSEL, CounterKind::PlusOne, 2),
                ME.has_subtype(VESSEL, Subtype::Demon, true),
                ME.has_subtype(VESSEL, Subtype::Cleric, true),
                ME.casts(BOLT),
                ME.targets(VESSEL),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, VESSEL, 1),
            ]),
    ];

/// One creature dies attacking and draws a card, and one that stayed home deals 1 damage.
pub const WAS_ATTACKING: &[Scenario] =
    &[
        Scenario::new(
            "Garna draws for an attacker that died and deals damage for another creature",
        )
        .interaction(&[BOLT])
        .hand(P0, &[BOLT, BOLT])
        .battlefield(P0, &[GARNA, ELK, BEAR, MOUNTAIN, MOUNTAIN])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELK),
            ME.done_attacking(),
            ME.casts(BOLT),
            ME.targets(ELK),
            Resolve,
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            THEM.life(20),
            ME.casts(BOLT),
            ME.targets(BEAR),
            Resolve,
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            THEM.life(19),
        ]),
    ];

/// The Familiar returns with one counter fewer than it had, and with none left stays dead.
pub const ONE_FEWER: &[Scenario] = &[
    Scenario::new("Nine-Lives Familiar returns with one fewer revival counter")
        .interaction(&[BOLT])
        .hand(P0, &[FAMILIAR, BOLT])
        .battlefield(P0, &[names::SWAMP, names::SWAMP, names::SWAMP, MOUNTAIN])
        .actions(&[
            ME.casts(FAMILIAR),
            Resolve,
            ME.counters(FAMILIAR, CounterKind::Revival, 8),
            ME.casts(BOLT),
            ME.targets(FAMILIAR),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, FAMILIAR, 1),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.counters(FAMILIAR, CounterKind::Revival, 7),
        ]),
    Scenario::new("Nine-Lives Familiar with its last revival counter returns with none")
        .interaction(&[BOLT])
        .hand(P0, &[BOLT, BOLT])
        .permanents(
            P0,
            &[
                Permanent::new(FAMILIAR).counters(CounterKind::Revival, 1),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .actions(&[
            ME.casts(BOLT),
            ME.targets(FAMILIAR),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(FAMILIAR, 1),
            ME.counters(FAMILIAR, CounterKind::Revival, 0),
            ME.casts(BOLT),
            ME.targets(FAMILIAR),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, FAMILIAR, 1),
        ]),
    // CR 110.2a: "that object enters the battlefield under that player's control unless the
    // effect states otherwise".
    Scenario::new("a stolen Nine-Lives Familiar returns to the player who controlled it")
        .interaction(&[BOLT, names::CONTROL_MAGIC])
        .hand(P0, &[names::CONTROL_MAGIC, BOLT])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                MOUNTAIN,
            ],
        )
        .permanents(
            P1,
            &[Permanent::new(FAMILIAR).counters(CounterKind::Revival, 3)],
        )
        .actions(&[
            ME.casts(names::CONTROL_MAGIC),
            Resolve,
            ME.controls(FAMILIAR, 1),
            ME.casts(BOLT),
            ME.targets(FAMILIAR),
            Resolve,
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, FAMILIAR, 1),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.controls(FAMILIAR, 1),
            ME.counters(FAMILIAR, CounterKind::Revival, 2),
        ]),
];

/// The Ooze's fight marks a creature, which counts however it dies later in the turn. A creature
/// it did not damage does not.
pub const DAMAGED_BY_THIS: &[Scenario] =
    &[
        Scenario::new(
            "Predator Ooze grows as a creature it dealt damage to dies later in the turn",
        )
        .interaction(&[BOLT, names::PREY_UPON])
        .hand(P0, &[names::PREY_UPON, BOLT, BOLT])
        .battlefield(P0, &[OOZE, names::FOREST, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEAR, ELK])
        .actions(&[
            ME.casts(names::PREY_UPON),
            ME.targets(BEAR),
            Resolve,
            THEM.controls(BEAR, 1),
            ME.casts(BOLT),
            ME.targets(ELK),
            Resolve,
            stack(0),
            ME.casts(BOLT),
            ME.targets(BEAR),
            Resolve,
            stack(1),
            Resolve,
            ME.counters(OOZE, CounterKind::PlusOne, 1),
        ]),
    ];

/// X is 2 in each: the damaged player's permanents with that mana value are destroyed, and their
/// controller's alone, also once the Hellkite has left.
pub const DAMAGED_PLAYERS: &[Scenario] = &[
    Scenario::new("Steel Hellkite destroys the damaged player's permanents with mana value X")
        .interaction(&[names::LLANOWAR_ELVES])
        .battlefield(P0, &[HELLKITE, ELK, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ELK, BEAR, names::LLANOWAR_ELVES])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(HELLKITE),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            ME.activates(HELLKITE, 1),
            ME.x(2),
            Resolve,
            THEM.controls(ELK, 0),
            THEM.controls(BEAR, 0),
            THEM.controls(names::LLANOWAR_ELVES, 1),
            ME.controls(ELK, 1),
        ]),
    Scenario::new("what Steel Hellkite destroys can regenerate")
        .interaction(&[names::REKNIT])
        .hand(P0, &[names::REKNIT])
        .battlefield(
            P0,
            &[HELLKITE, MOUNTAIN, MOUNTAIN, names::FOREST, names::FOREST],
        )
        .battlefield(P1, &[BEAR, ELK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(HELLKITE),
            advance_to(1, TurnStep::PostcombatMain),
            ME.activates(HELLKITE, 1),
            ME.x(2),
            ME.casts(names::REKNIT),
            ME.targets(BEAR),
            Resolve,
            Resolve,
            THEM.controls(BEAR, 1),
            THEM.controls(ELK, 0),
        ]),
    Scenario::new("Steel Hellkite that damaged nobody destroys nothing")
        .battlefield(P0, &[HELLKITE, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ELK])
        .actions(&[
            ME.activates(HELLKITE, 1),
            ME.x(2),
            Resolve,
            THEM.controls(ELK, 1),
        ]),
    Scenario::new(
        "Steel Hellkite exiled in response still destroys the damaged player's permanents",
    )
    .interaction(&[names::SWORDS_TO_PLOWSHARES])
    .hand(P0, &[names::SWORDS_TO_PLOWSHARES])
    .battlefield(P0, &[HELLKITE, MOUNTAIN, MOUNTAIN, names::PLAINS])
    .battlefield(P1, &[ELK])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(HELLKITE),
        advance_to(1, TurnStep::PostcombatMain),
        ME.activates(HELLKITE, 1),
        ME.x(2),
        ME.casts(names::SWORDS_TO_PLOWSHARES),
        ME.targets(HELLKITE),
        Resolve,
        ME.has(Zone::Exile, HELLKITE, 1),
        THEM.controls(ELK, 1),
        Resolve,
        THEM.controls(ELK, 0),
    ]),
];

/// "Exile target nonland card in a graveyard that was put there from anywhere this turn. Copy
/// it. You may cast the copy without paying its mana cost." A card that was there before the
/// turn began is no target, so the one that resolved this turn is the only one.
const REENACTED: &[Scenario] =
    &[
        Scenario::new("Reenact the Crime casts a copy of the instant that resolved this turn")
            .interaction(&[BOLT, names::SWORDS_TO_PLOWSHARES])
            .hand(P0, &[BOLT, REENACT])
            .battlefield(
                P0,
                &[
                    MOUNTAIN,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .graveyard(P1, &[names::SWORDS_TO_PLOWSHARES])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(REENACT),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(14),
                ME.has(Zone::Exile, BOLT, 1),
                THEM.has(Zone::Graveyard, names::SWORDS_TO_PLOWSHARES, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (HARVESTER, PUT_THERE_THIS_TURN),
    (VESSEL, NOT_A_DEMON),
    (GARNA, WAS_ATTACKING),
    (FAMILIAR, ONE_FEWER),
    (OOZE, DAMAGED_BY_THIS),
    (HELLKITE, DAMAGED_PLAYERS),
    (REENACT, REENACTED),
];
