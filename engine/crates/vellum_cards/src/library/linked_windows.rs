//! What each object keeps apart from every other: the cards exiled with it, the tokens created with
//! it, and the permissions to play what it exiled ([CR 607.2a]). A card exiled as its spell resolves
//! is suspended, and a delayed return names one exiled card.
//!
//! [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a

use vellum_card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Seat, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::names;

const NECROPOTENCE: &str = names::NECROPOTENCE;
const BANDIT: &str = names::BLIGHTWING_BANDIT;
const COURT: &str = names::COURT_OF_LOCTHWAIN;
const ARTISANS: &str = names::FAERIE_ARTISANS;
const GANDALF: &str = names::GANDALF_OF_THE_SECRET_FIRE;
const LOBELIA: &str = names::LOBELIA_DEFENDER_OF_BAG_END;
const SHELOB: &str = names::SHELOB_DREAD_WEAVER;

/// An artifact that keeps cards exiled with it.
const DIARY: &str = names::RIVER_SONGS_DIARY;
const BOLT: &str = names::LIGHTNING_BOLT;
const COUNTERSPELL: &str = names::COUNTERSPELL;
/// {1}{G}, a 2/2.
const BEARS: &str = names::GRIZZLY_BEARS;
/// {G}, a 1/1 with "{T}: Add {G}."
const ELVES: &str = names::LLANOWAR_ELVES;
/// An artifact with "Equip {1}".
const SCIMITAR: &str = names::LEONIN_SCIMITAR;
/// "Discard a card: This creature gets +1/+1 until end of turn."
const MONGREL: &str = names::WILD_MONGREL;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const OTHER: Player = Player(P2);

const fn castable(player: Seat, zone: Zone, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player,
        zone,
        card,
        available,
    })
}

/// Casts `card` without paying its mana cost, where it may be cast for its cost too.
const fn casts_free(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::FREE,
    }
}

const NECROPOTENCES: &[Scenario] = &[
    Scenario::new("Necropotence returns each card it exiled at its controller's next end step")
        .battlefield(P0, &[NECROPOTENCE])
        .library(P0, &[ISLAND, SWAMP, MOUNTAIN, MOUNTAIN])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.activates(NECROPOTENCE, 2),
            Resolve,
            ME.activates(NECROPOTENCE, 2),
            Resolve,
            ME.life(18),
            ME.has(Zone::Exile, ISLAND, 1),
            ME.has(Zone::Exile, SWAMP, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.passes(),
            Action::order_trigger(P0, NECROPOTENCE, 3),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
            ME.has(Zone::Hand, SWAMP, 1),
            // The draw step of its controller's next turn is skipped.
            advance_to(3, TurnStep::PrecombatMain),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new(
        "a card exiled with Necropotence on an opponent's turn waits for its own end step",
    )
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[NECROPOTENCE])
    .library(P0, &[ISLAND, SWAMP, MOUNTAIN, MOUNTAIN])
    .library(P1, &[ISLAND; 4])
    .actions(&[
        ME.activates(NECROPOTENCE, 2),
        Resolve,
        advance_to(3, TurnStep::PrecombatMain),
        ME.has(Zone::Exile, ISLAND, 1),
        ME.has_cards(Zone::Hand, 0),
        advance_to(3, TurnStep::End),
        Resolve,
        ME.has(Zone::Hand, ISLAND, 1),
    ]),
    Scenario::new("Necropotence exiles a card its controller discards")
        .interaction(&[MONGREL])
        .battlefield(P0, &[NECROPOTENCE, MONGREL])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.activates(MONGREL, 0),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Graveyard, BEARS, 0),
        ]),
];

const BANDITS: &[Scenario] = &[
    Scenario::new("Blightwing Bandit's card is played with mana of any type after it has left")
        .interaction(&[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[BANDIT, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT, BOLT])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[BEARS, ISLAND, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BANDIT),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            Resolve,
            ME.has(Zone::Graveyard, BANDIT, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Blightwing Bandit takes the top card of the opponent whose turn it is")
        .seats(3)
        .interaction(&[BOLT])
        .at(3, P2, TurnStep::PrecombatMain)
        .battlefield(P0, &[BANDIT, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P1, &[ISLAND; 2])
        .library(P2, &[SWAMP; 2])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            OTHER.has(Zone::Exile, SWAMP, 1),
            THEM.has_cards(Zone::Exile, 0),
        ]),
];

/// The opponent's turn before an upkeep that Court of Locthwain triggers in.
const BEFORE_UPKEEP: Scenario = Scenario::setup()
    .interaction(&[ELVES])
    .at(2, P1, TurnStep::PostcombatMain)
    .library(P0, &[ISLAND; 4]);

/// Court of Locthwain in hand, whose controller becomes the monarch with it.
const CROWNED: Scenario = Scenario::setup()
    .interaction(&[ELVES])
    .battlefield(P0, &[SWAMP; 4])
    .hand(P0, &[COURT])
    .library(P0, &[ISLAND; 8])
    // The opponent draws the second card between the two that the Court exiles.
    .library(P1, &[ISLAND, BEARS, ISLAND, ELVES, ISLAND, ISLAND]);

const COURTS: &[Scenario] = &[
    BEFORE_UPKEEP
        .titled("a player who isn't the monarch pays for what Court of Locthwain exiles")
        .battlefield(P0, &[COURT, MOUNTAIN])
        .library(P1, &[ELVES, ISLAND, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            THEM.has(Zone::Exile, ELVES, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(ELVES),
            Resolve,
            ME.controls(ELVES, 1),
            ME.tapped(MOUNTAIN, 1),
        ]),
    CROWNED
        .titled("the monarch casts one spell exiled with Court of Locthwain for nothing")
        .actions(&[
            ME.casts(COURT),
            Resolve,
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            advance_to(5, TurnStep::Upkeep),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, ELVES, 1),
            advance_to(5, TurnStep::PrecombatMain),
            casts_free(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(SWAMP, 0),
            // The other card may still be cast, but only for its cost.
            ME.casts(ELVES),
            Resolve,
            ME.controls(ELVES, 1),
            ME.tapped(SWAMP, 1),
        ]),
    BEFORE_UPKEEP
        .titled("a player who isn't the monarch has no free cast from Court of Locthwain")
        .battlefield(P0, &[COURT])
        .library(P1, &[ELVES, ISLAND, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            castable(P0, Zone::Exile, ELVES, false),
        ]),
    Scenario::new("a land exiled with Court of Locthwain is played")
        .at(2, P1, TurnStep::PostcombatMain)
        .battlefield(P0, &[COURT])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[MOUNTAIN, ISLAND, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(MOUNTAIN),
            ME.controls(MOUNTAIN, 1),
        ]),
];

const COPIES: &[Scenario] = &[
    Scenario::new("each Faerie Artisans exiles only the tokens it created")
        .interaction(&[ELVES, BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        // The Lightning Bolt lets its holder respond, so each trigger waits on the stack.
        .battlefield(P0, &[ARTISANS, ARTISANS, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .hand(P1, &[BEARS, ELVES])
        .actions(&[
            THEM.casts(BEARS),
            Resolve,
            Resolve,
            Resolve,
            ME.controls(BEARS, 2),
            THEM.casts(ELVES),
            Resolve,
            // Each trigger now exiles another token, so their order matters.
            ME.answers(DecisionKind::TriggerOrder, Pick::Card { card: ARTISANS }),
            Resolve,
            ME.controls(BEARS, 1),
            ME.controls(ELVES, 1),
            Resolve,
            ME.controls(BEARS, 0),
            ME.controls(ELVES, 2),
            THEM.controls(BEARS, 1),
        ]),
    Scenario::new("Faerie Artisans that has left still copies and exiles its other token")
        .interaction(&[ELVES, BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ARTISANS])
        .battlefield(P1, &[FOREST, FOREST, FOREST, MOUNTAIN])
        .hand(P1, &[BEARS, ELVES, BOLT])
        .actions(&[
            THEM.casts(BEARS),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
            THEM.casts(ELVES),
            Resolve,
            THEM.casts(BOLT),
            THEM.targets(ARTISANS),
            Resolve,
            ME.has(Zone::Graveyard, ARTISANS, 1),
            Resolve,
            ME.controls(ELVES, 1),
            ME.controls(BEARS, 0),
        ]),
];

/// Gandalf of the Secret Fire on the opponent's turn, with a Lightning Bolt to cast.
const ON_THEIR_TURN: Scenario = Scenario::setup()
    .interaction(&[BOLT])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[GANDALF, MOUNTAIN])
    .hand(P0, &[BOLT])
    .library(P0, &[ISLAND; 6])
    .library(P1, &[ISLAND; 6]);

const SUSPENDS: &[Scenario] = &[
    ON_THEIR_TURN
        .titled("Gandalf of the Secret Fire suspends a spell, which is cast again three turns on")
        // The opponent's own Lightning Bolt lets them respond to each thing on the stack.
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.passes(),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(17),
            ME.has(Zone::Exile, BOLT, 1),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.done_attacking(),
            advance_to(5, TurnStep::Upkeep),
            Resolve,
            advance_to(5, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.done_attacking(),
            ME.has(Zone::Exile, BOLT, 1),
            advance_to(7, TurnStep::Upkeep),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
            ME.has(Zone::Graveyard, BOLT, 1),
        ]),
    ON_THEIR_TURN
        .titled("a countered spell is not suspended by Gandalf of the Secret Fire")
        .interaction(&[BOLT])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.casts(COUNTERSPELL),
            ME.has(Zone::Graveyard, BOLT, 1),
            ME.has(Zone::Exile, BOLT, 0),
        ]),
    ON_THEIR_TURN
        .titled("Gandalf of the Secret Fire leaves a spell cast on its controller's turn alone")
        .at(1, P0, TurnStep::PrecombatMain)
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.has(Zone::Graveyard, BOLT, 1),
        ]),
];

const PLAY: Action = ME.answers(DecisionKind::Mode, Pick::Number { n: 0 });
const DRAIN: Action = ME.answers(DecisionKind::Mode, Pick::Number { n: 1 });

const LOBELIAS: &[Scenario] = &[
    Scenario::new("Lobelia plays one of the cards she took from two opponents")
        .seats(3)
        .interaction(&[ELVES])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SCIMITAR])
        .hand(P0, &[LOBELIA])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[BEARS, ISLAND, ISLAND])
        .library(P2, &[ELVES, ISLAND, ISLAND])
        .actions(&[
            ME.casts(LOBELIA),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            OTHER.has(Zone::Exile, ELVES, 1),
            castable(P0, Zone::Exile, BEARS, false),
            advance_to(4, TurnStep::PrecombatMain),
            ME.activates(LOBELIA, 1),
            PLAY,
            Resolve,
            castable(P0, Zone::Exile, ELVES, true),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            castable(P0, Zone::Exile, ELVES, false),
        ]),
    Scenario::new("Lobelia plays a land she exiled and no card exiled with another object")
        .interaction(&[ELVES, DIARY])
        .permanents(
            P0,
            &[
                Permanent::new(LOBELIA).exiled_with(&[MOUNTAIN]),
                Permanent::new(DIARY).exiled_with(&[ELVES]),
                Permanent::new(SCIMITAR),
            ],
        )
        .actions(&[
            ME.activates(LOBELIA, 1),
            PLAY,
            ME.picks(SCIMITAR),
            Resolve,
            ME.plays(MOUNTAIN),
            ME.controls(MOUNTAIN, 1),
        ]),
    Scenario::new("Lobelia drains each opponent")
        .seats(3)
        .battlefield(P0, &[LOBELIA, SCIMITAR])
        .actions(&[
            ME.activates(LOBELIA, 1),
            DRAIN,
            Resolve,
            ME.life(22),
            THEM.life(18),
            OTHER.life(18),
        ]),
];

const SHELOBS: &[Scenario] = &[
    Scenario::new("Shelob returns a creature card it exiled to its owner's graveyard for counters")
        .interaction(&[BOLT])
        .battlefield(P0, &[SHELOB, MOUNTAIN, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[BOLT])
        .library(P0, &[ISLAND; 3])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            ME.activates(SHELOB, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            ME.counters(SHELOB, CounterKind::PlusOne, 2),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("Shelob takes a creature card with mana value X that it exiled")
        .interaction(&[ELVES])
        .permanents(
            P0,
            &[
                Permanent::new(SHELOB).exiled_with(&[BEARS, ELVES]),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
            ],
        )
        .actions(&[
            ME.activates(SHELOB, 2),
            ME.x(2),
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(BEARS, 1),
            ME.controls(ELVES, 0),
        ]),
    Scenario::new("Shelob pays with the one creature card among those exiled with it")
        .permanents(
            P0,
            &[
                Permanent::new(SHELOB).exiled_with(&[SCIMITAR, BEARS]),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
            ],
        )
        .library(P0, &[ISLAND; 3])
        .actions(&[
            ME.activates(SHELOB, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Exile, SCIMITAR, 1),
            Resolve,
            ME.counters(SHELOB, CounterKind::PlusOne, 2),
        ]),
];

pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (NECROPOTENCE, NECROPOTENCES),
    (BANDIT, BANDITS),
    (COURT, COURTS),
    (ARTISANS, COPIES),
    (GANDALF, SUSPENDS),
    (LOBELIA, LOBELIAS),
    (SHELOB, SHELOBS),
];
