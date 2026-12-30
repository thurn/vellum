//! Groups of cards exiled with one permanent, and what each group is good for: which are returned,
//! played or put onto the battlefield, by whom, and until when ([CR 400.7], [CR 607.2a],
//! [CR 610.3]). Cards in exile that a counter marks belong to no permanent, so what put the counter
//! there doesn't matter.
//!
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
//! [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
//! [CR 610.3]: https://yawgatog.com/resources/magic-rules/#R6103

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::spell_control::WON_SEED;
use crate::names;

const MIRROR: &str = names::MIRROR_OF_LIFE_TRAPPING;
const BRAIN: &str = names::ELDER_BRAIN;
const DEVOURER: &str = names::INTELLECT_DEVOURER;
const SHIP: &str = names::NAUTILOID_SHIP;
const CAPTAIN: &str = names::CAPTAIN_NGHATHROD;
const TASHA: &str = names::TASHA_THE_WITCH_QUEEN;
const ALAUNDO: &str = names::ALAUNDO_THE_SEER;

const BEARS: &str = names::GRIZZLY_BEARS;
const ELVES: &str = names::LLANOWAR_ELVES;
const GIANT: &str = names::HILL_GIANT;
const BOLT: &str = names::LIGHTNING_BOLT;
const MURDER: &str = names::MURDER;
const INVERT: &str = names::INVERT_POLARITY;
const RIFT_BOLT: &str = names::RIFT_BOLT;
const JACE: &str = names::JACE_BELEREN;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

const THIRD: Player = Player(P2);

const fn may_cast(card: &'static str) -> Action {
    ME.chooses(DecisionKind::CastOffer, card)
}

const fn attacks_player(defender: Player) -> Action {
    ME.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// "Whenever a creature enters, if it was cast, exile it, then return all other permanent cards
/// exiled with this artifact to the battlefield under their owners' control."
pub const ONE_CREATURE_FOR_ANOTHER: &[Scenario] = &[
    Scenario::new("each creature cast takes the place of the one exiled before it")
        .interaction(&[GIANT])
        .battlefield(
            P0,
            &[
                MIRROR, FOREST, FOREST, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[BEARS, GIANT])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            ME.casts(GIANT),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, GIANT, 1),
            // Grizzly Bears was returned and not cast, so it stays.
            ME.controls(BEARS, 1),
            stack(0),
        ]),
    Scenario::new("a creature that died in response still brings back the others")
        .interaction(&[GIANT, BOLT])
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN])
        .permanents(P0, &[Permanent::new(MIRROR).exiled_with(&[GIANT])])
        .hand(P0, &[BEARS, BOLT])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            stack(1),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(GIANT, 1),
        ]),
    Scenario::new("an instant card exiled with it stays in exile")
        .interaction(&[GIANT, BOLT])
        .battlefield(P0, &[FOREST, FOREST])
        .permanents(
            P0,
            &[Permanent::new(MIRROR).exiled_with(&[GIANT, BOLT, ISLAND])],
        )
        .hand(P0, &[BEARS])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            Resolve,
            ME.controls(GIANT, 1),
            ME.controls(ISLAND, 1),
            ME.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Exile, BEARS, 1),
        ]),
    Scenario::new("two of them each return only what they exiled themselves")
        .interaction(&[GIANT])
        .battlefield(
            P0,
            &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, FOREST],
        )
        .permanents(P0, &[Permanent::new(MIRROR), Permanent::new(MIRROR)])
        .hand(P0, &[GIANT, BEARS])
        .actions(&[
            // The first to resolve exiles Hill Giant, and the second finds nothing to exile.
            ME.casts(GIANT),
            Resolve,
            stack(2),
            Resolve,
            ME.has(Zone::Exile, GIANT, 1),
            Resolve,
            ME.has(Zone::Exile, GIANT, 1),
            // Grizzly Bears goes with one of them, and the one with Hill Giant returns it.
            ME.casts(BEARS),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, MIRROR),
            Resolve,
            Resolve,
            ME.controls(GIANT, 1),
            ME.has(Zone::Exile, BEARS, 1),
        ]),
    Scenario::new("each card returns to the player who owns it")
        .interaction(&[GIANT])
        .battlefield(P0, &[MIRROR, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P0, &[GIANT])
        .hand(P1, &[BEARS])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(GIANT),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, GIANT, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BEARS),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            ME.controls(GIANT, 1),
        ]),
    // The player who took the spell didn't cast it, and "if it was cast" doesn't ask who did.
    Scenario::new("a creature spell taken from the player who cast it was cast")
        .seed(WON_SEED)
        .interaction(&[INVERT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[MIRROR, ISLAND, ISLAND, MOUNTAIN])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P0, &[INVERT])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(INVERT),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
        ]),
];

/// "Whenever this creature attacks a player, exile all cards from that player's hand, then they
/// draw that many cards. You may play lands and cast spells from among the exiled cards for as
/// long as they remain exiled. If you cast a spell this way, you may spend mana as though it were
/// mana of any color to cast it."
pub const HAND_FOR_A_NEW_ONE: &[Scenario] = &[
    Scenario::new("a land and a spell of the exiled hand are played with mana of any color")
        .battlefield(P0, &[BRAIN, ISLAND])
        .hand(P1, &[BEARS, FOREST])
        .library(P1, &[SWAMP, SWAMP, SWAMP])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BRAIN),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, FOREST, 1),
            THEM.has(Zone::Hand, SWAMP, 2),
            advance_to(1, TurnStep::PostcombatMain),
            ME.plays(FOREST),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.controls(FOREST, 1),
            THEM.has_cards(Zone::Exile, 0),
        ]),
    Scenario::new("the exiled cards are still played once it has died")
        .interaction(&[MURDER])
        .battlefield(P0, &[BRAIN, ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[BEARS])
        .library(P1, &[MURDER, SWAMP])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BRAIN),
            Resolve,
            ME.passes(),
            THEM.casts(MURDER),
            ME.has(Zone::Graveyard, BRAIN, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("attacking a planeswalker leaves the hand alone")
        .interaction(&[JACE])
        .battlefield(P0, &[BRAIN])
        .battlefield(P1, &[JACE])
        .hand(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BRAIN),
            ME.chooses(DecisionKind::AttackTarget, JACE),
            stack(0),
            THEM.has(Zone::Hand, BEARS, 1),
        ]),
    Scenario::new("only the attacked player of three loses their hand")
        .seats(3)
        .interaction(&[GIANT])
        .battlefield(P0, &[BRAIN])
        .hand(P1, &[BEARS])
        .hand(P2, &[GIANT])
        .library(P1, &[ISLAND, ISLAND])
        .library(P2, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BRAIN),
            attacks_player(THIRD),
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
            THIRD.has(Zone::Exile, GIANT, 1),
            THIRD.has(Zone::Hand, ISLAND, 1),
        ]),
    // CR 800.4a: "When a player leaves the game, all objects (see rule 109) owned by that player
    // leave the game".
    Scenario::new("the attacked player leaves with the trigger on the stack")
        .seats(3)
        .interaction(&[GIANT])
        .battlefield(P0, &[BRAIN])
        .hand(P1, &[BEARS])
        .hand(P2, &[GIANT])
        .library(P1, &[ISLAND, ISLAND])
        .library(P2, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BRAIN),
            attacks_player(THIRD),
            stack(1),
            Action::Concede { player: P2 },
            Resolve,
            stack(0),
            THEM.has(Zone::Hand, BEARS, 1),
            ME.has_cards(Zone::Exile, 0),
        ]),
];

/// "When this creature enters, each opponent exiles a card from their hand until this creature
/// leaves the battlefield." and "You may play lands and cast spells from among cards exiled with
/// this creature. If you cast a spell this way, you may spend mana as though it were mana of any
/// color to cast it."
pub const EXILED_WHILE_IT_STAYS: &[Scenario] = &[
    Scenario::new("each opponent's card comes back but for the one that was cast")
        .seats(3)
        .interaction(&[GIANT, MURDER])
        .battlefield(P0, &[SWAMP; 9])
        .hand(P0, &[DEVOURER, MURDER])
        .hand(P1, &[BEARS, ISLAND])
        .hand(P2, &[GIANT, ISLAND])
        .actions(&[
            ME.casts(DEVOURER),
            Resolve,
            Resolve,
            THEM.picks(BEARS),
            THIRD.picks(GIANT),
            THEM.has(Zone::Exile, BEARS, 1),
            THIRD.has(Zone::Exile, GIANT, 1),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.casts(MURDER),
            ME.targets(DEVOURER),
            Resolve,
            THIRD.has(Zone::Hand, GIANT, 1),
            ME.controls(BEARS, 1),
            THEM.has(Zone::Hand, BEARS, 0),
        ]),
    Scenario::new("nothing is exiled once it has left in response")
        .interaction(&[MURDER])
        .battlefield(P0, &[SWAMP; 4])
        .battlefield(P1, &[SWAMP; 3])
        .hand(P0, &[DEVOURER])
        .hand(P1, &[MURDER, BEARS])
        .actions(&[
            ME.casts(DEVOURER),
            Resolve,
            ME.passes(),
            THEM.casts(MURDER),
            Resolve,
            stack(0),
            THEM.has(Zone::Hand, BEARS, 1),
            THEM.has_cards(Zone::Exile, 0),
        ]),
    Scenario::new("a land exiled with it is played from exile")
        .battlefield(P0, &[SWAMP; 4])
        .hand(P0, &[DEVOURER, PLAINS])
        .hand(P1, &[ISLAND])
        .actions(&[
            ME.casts(DEVOURER),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, ISLAND, 1),
            ME.plays(ISLAND),
            ME.controls(ISLAND, 1),
            THEM.has_cards(Zone::Exile, 0),
        ]),
];

/// "When this Vehicle enters, exile target player's graveyard. Whenever this Vehicle deals combat
/// damage to a player, you may put a creature card exiled with this Vehicle onto the battlefield
/// under your control."
pub const CREATURES_ABOARD: &[Scenario] =
    &[
        Scenario::new("a creature card of the exiled graveyard comes in under your control")
            .interaction(&[BOLT, GIANT])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, GIANT])
            .hand(P0, &[SHIP])
            .graveyard(P1, &[BEARS, BOLT])
            .library(P0, &[ISLAND, ISLAND])
            .library(P1, &[ISLAND, ISLAND])
            .actions(&[
                ME.casts(SHIP),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Exile, BEARS, 1),
                THEM.has(Zone::Exile, BOLT, 1),
                ME.activates(SHIP, 2),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(SHIP, 2),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SHIP),
                advance_to(3, TurnStep::CombatDamage),
                Resolve,
                ME.yes(),
                ME.controls(BEARS, 1),
                THEM.has(Zone::Exile, BOLT, 1),
            ]),
    ];

/// "Whenever a Horror you control deals combat damage to a player, that player mills that many
/// cards. At the beginning of your end step, choose target artifact or creature card in an
/// opponent's graveyard that was put there from their library this turn. Put it onto the
/// battlefield under your control."
pub const TAKEN_FROM_THE_MILL: &[Scenario] =
    &[Scenario::new("only a card milled this turn is taken")
        .interaction(&[GIANT])
        .battlefield(P0, &[CAPTAIN])
        .graveyard(P1, &[GIANT])
        .library(P1, &[ISLAND, ISLAND, BEARS, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CAPTAIN),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Graveyard, ISLAND, 2),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.has(Zone::Graveyard, GIANT, 1),
        ])];

/// "+1: Draw a card. For each opponent, exile up to one target instant or sorcery card from that
/// player's graveyard and put a page counter on it. −3: You may cast a spell from among cards in
/// exile with page counters on them without paying its mana cost." and "Whenever you cast a spell
/// you don't own, create a 3/3 black Demon creature token."
pub const PAGES: &[Scenario] =
    &[
        Scenario::new("a page of each opponent's graveyard, and one is cast by the next of them")
            .seats(3)
            .interaction(&[BOLT, MURDER])
            .permanents(
                P0,
                &[Permanent::new(TASHA).counters(CounterKind::Loyalty, 4)],
            )
            .graveyard(P1, &[BOLT])
            .graveyard(P2, &[MURDER])
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .library(P1, &[ISLAND, ISLAND])
            .library(P2, &[ISLAND, ISLAND])
            .actions(&[
                ME.activates(TASHA, 1),
                ME.target_count(2),
                ME.targets(BOLT),
                Resolve,
                ME.has(Zone::Hand, ISLAND, 1),
                THEM.has(Zone::Exile, BOLT, 1),
                THIRD.has(Zone::Exile, MURDER, 1),
                advance_to(4, TurnStep::PrecombatMain),
                ME.activates(TASHA, 2),
                Resolve,
                may_cast(BOLT),
                ME.targets_player(THEM),
                // Tasha's trigger is above the spell.
                stack(2),
                Resolve,
                ME.token_pt("Demon Token", 3, 3),
                Resolve,
                THEM.life(17),
                THIRD.has(Zone::Exile, MURDER, 1),
            ]),
    ];

/// "{T}: Draw a card, then exile a card from your hand and put a number of time counters on it
/// equal to its mana value. It gains "When the last time counter is removed from this card, if
/// it's exiled, you may cast it without paying its mana cost. If you cast a creature spell this
/// way, it gains haste until end of turn." Then remove a time counter from each other card you own
/// in exile."
pub const TIME_FORETOLD: &[Scenario] = &[
    Scenario::new("the next card exiled takes a counter from the first, which is cast with haste")
        .interaction(&[ELVES, GIANT])
        .battlefield(P0, &[ALAUNDO])
        .hand(P0, &[ELVES, GIANT])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(ALAUNDO, 0),
            Resolve,
            ME.picks(ELVES),
            // Its own counter stays: only other cards lose one.
            ME.has(Zone::Exile, ELVES, 1),
            stack(0),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(ALAUNDO, 0),
            Resolve,
            ME.picks(GIANT),
            stack(1),
            Resolve,
            may_cast(ELVES),
            Resolve,
            ME.controls(ELVES, 1),
            // Llanowar Elves came this turn and attacks.
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELVES),
            advance_to(3, TurnStep::EndOfCombat),
            THEM.life(19),
        ]),
    Scenario::new("a land gets no counters and never triggers")
        .battlefield(P0, &[ALAUNDO])
        .hand(P0, &[ISLAND])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(ALAUNDO, 0),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(ALAUNDO, 0),
            Resolve,
            stack(0),
            ME.has(Zone::Exile, ISLAND, 2),
        ]),
    Scenario::new("a suspended card loses a counter too")
        .interaction(&[RIFT_BOLT])
        .battlefield(P0, &[ALAUNDO, MOUNTAIN])
        .hand(P0, &[RIFT_BOLT])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(RIFT_BOLT, 1),
            ME.activates(ALAUNDO, 0),
            Resolve,
            stack(1),
            Resolve,
            may_cast(RIFT_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MIRROR, ONE_CREATURE_FOR_ANOTHER),
    (BRAIN, HAND_FOR_A_NEW_ONE),
    (DEVOURER, EXILED_WHILE_IT_STAYS),
    (SHIP, CREATURES_ABOARD),
    (CAPTAIN, TAKEN_FROM_THE_MILL),
    (TASHA, PAGES),
    (ALAUNDO, TIME_FORETOLD),
];
