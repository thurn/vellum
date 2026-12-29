//! A choice or a permission that belongs to one permanent: an opponent chosen in secret, whom only
//! the player who chose can reveal (Stalking Leonin), one spell on each player's turn from among the
//! cards a permanent exiled that the player doesn't own (Ian Malcolm, Chaotician), and a cast that an
//! exiled card's owner is allowed for as long as it stays exiled (Aerial Extortionist). A permanent
//! that leaves and returns is a new object, bound to none of it ([CR 400.7]).
//!
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::{names, props};

const LEONIN: &str = names::STALKING_LEONIN;
const IAN: &str = names::IAN_MALCOLM_CHAOTICIAN;
const EXTORTIONIST: &str = names::AERIAL_EXTORTIONIST;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const TREASON: &str = names::ACT_OF_TREASON;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEAR: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;

const MAIN: TurnStep = TurnStep::PrecombatMain;

/// Whether `player` is offered a cast of `card` from exile.
const fn castable(player: Player, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        zone: Zone::Exile,
        card,
        available,
    })
}

/// Player 0 casts Stalking Leonin on turn 1, and player 1 has a creature to attack with on turn 2.
const STALKS: Scenario = Scenario::new("stalks")
    .battlefield(P0, &[names::PLAINS; 4])
    .hand(P0, &[LEONIN])
    .battlefield(P1, &[BEAR])
    .library(P0, &[names::PLAINS; 4])
    .library(P1, &[names::ISLAND; 4]);

const REVEALED: &[Scenario] = &[
    STALKS
        .titled("Stalking Leonin exiles an attacker of the chosen opponent, and only once")
        .battlefield(P1, &[BEAR, ELK])
        .actions(&[
            ME.casts(LEONIN),
            Resolve,
            // The only opponent is chosen without a question.
            Resolve,
            ME.can_activate(LEONIN, false),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEAR),
            THEM.attacks_with(ELK),
            ME.activates(LEONIN, 1),
            ME.targets(BEAR),
            THEM.has(Zone::Exile, BEAR, 1),
            THEM.controls(ELK, 1),
            ME.controls(LEONIN, 1),
        ]),
    STALKS
        .titled("A Stalking Leonin that returns chooses again and can be activated again")
        .interaction(&[CLOUDSHIFT])
        .hand(P0, &[LEONIN, CLOUDSHIFT])
        .battlefield(P1, &[BEAR, ELK])
        .actions(&[
            ME.casts(LEONIN),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(BEAR),
            THEM.attacks_with(ELK),
            ME.activates(LEONIN, 1),
            ME.targets(BEAR),
            Resolve,
            THEM.passes(),
            ME.can_activate(LEONIN, false),
            ME.casts(CLOUDSHIFT),
            Resolve,
            THEM.passes(),
            ME.activates(LEONIN, 1),
            Resolve,
            THEM.has(Zone::Exile, BEAR, 1),
            THEM.has(Zone::Exile, ELK, 1),
        ]),
    Scenario::new("A Stalking Leonin for which nobody was chosen can't be activated")
        .interaction(&[BOLT])
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[LEONIN, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[BEAR])
        .actions(&[
            ME.passes(),
            THEM.attacks_with(BEAR),
            ME.can_activate(LEONIN, false),
        ]),
];

/// A three-seat game in which player 0 casts Stalking Leonin and player 1 may attack.
const HUNTED: Scenario = POD
    .interaction(&[ADELINE, URZA, REKI, BOLT])
    .battlefield(
        P0,
        &[names::PLAINS, names::PLAINS, names::PLAINS, names::MOUNTAIN],
    )
    .hand(P0, &[LEONIN, BOLT])
    .battlefield(P1, &[BEAR])
    .library(P0, &[names::PLAINS; 4])
    .library(P1, &[names::ISLAND; 4])
    .library(P2, &[names::FOREST; 4]);

const REVEALED_OF_THREE: &[Scenario] = &[
    HUNTED
        .titled("Stalking Leonin reveals the chosen one of two opponents and exiles their attacker")
        .actions(&[
            Player(P0).casts(LEONIN),
            Resolve,
            Resolve,
            Player(P0).deciding(DecisionKind::ChooseObject, 2),
            Player(P0).chooses_player(Player(P1)),
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P0).passes(),
            Player(P1).attacks_with(BEAR),
            attacks(Player(P1), Player(P0)),
            Player(P0).activates(LEONIN, 1),
            Resolve,
            Player(P1).has(Zone::Exile, BEAR, 1),
        ]),
    HUNTED
        .titled("Stalking Leonin spares an attacker of an opponent who wasn't chosen")
        .actions(&[
            Player(P0).casts(LEONIN),
            Resolve,
            Resolve,
            Player(P0).chooses_player(Player(P2)),
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P0).passes(),
            Player(P1).attacks_with(BEAR),
            attacks(Player(P1), Player(P0)),
            Player(P0).activates(LEONIN, 1),
            Resolve,
            Player(P1).controls(BEAR, 1),
            Player(P1).passes(),
            Player(P0).can_activate(LEONIN, false),
        ]),
];

/// Player 1's Ian Malcolm has exiled two of player 1's cards, and player 0 has only Swamps.
const CHAOS: Scenario = Scenario::new("chaos")
    .battlefield(P0, &[names::SWAMP; 6])
    .permanents(
        P1,
        &[Permanent::new(IAN).exiled_with(&[BEAR, ELK, names::FOREST])],
    )
    .library(P0, &[names::SWAMP; 4])
    .library(P1, &[names::ISLAND; 4]);

const FOREIGN: &[Scenario] = &[
    CHAOS
        .titled(
            "Ian Malcolm lets each player cast one exiled card they don't own on their own turn",
        )
        .hand(P1, &[props::COLORLESS_CREATURE.card])
        .actions(&[
            castable(ME, ELK, true),
            // Passing or either creature spell: the Forest can't be played.
            ME.deciding(DecisionKind::Priority, 3),
            // Only Swamps pay for the green spell.
            ME.casts(BEAR),
            Resolve,
            ME.controls(BEAR, 1),
            castable(ME, ELK, false),
            advance_to(2, MAIN),
            castable(THEM, ELK, false),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, MAIN),
            castable(ME, ELK, true),
        ]),
    CHAOS
        .titled("A spell cast with Ian Malcolm and taken on the stack has used the one cast")
        .interaction(&[names::INVERT_POLARITY])
        // A seed whose first coin flip is won.
        .seed(0)
        .battlefield(P1, &[names::ISLAND, names::ISLAND, names::MOUNTAIN])
        .hand(P1, &[names::INVERT_POLARITY])
        .hand(P0, &[props::COLORLESS_CREATURE.card])
        .actions(&[
            ME.casts(BEAR),
            THEM.casts(names::INVERT_POLARITY),
            THEM.controls(BEAR, 1),
            castable(ME, ELK, false),
        ]),
    CHAOS
        .titled("Two Ian Malcolms each let a player cast one of the cards that they exiled")
        .interaction(&[names::MIRROR_GALLERY])
        .permanents(
            P1,
            &[
                Permanent::new(names::MIRROR_GALLERY),
                Permanent::new(IAN).exiled_with(&[BEAR]),
                Permanent::new(IAN).exiled_with(&[ELK]),
            ],
        )
        .actions(&[ME.casts(BEAR), Resolve, castable(ME, ELK, true)]),
    CHAOS
        .titled("An Ian Malcolm that returns lets nobody cast what it exiled before")
        .interaction(&[CLOUDSHIFT])
        .hand(P1, &[CLOUDSHIFT])
        .permanents(
            P1,
            &[
                Permanent::new(IAN).exiled_with(&[BEAR]),
                Permanent::new(names::PLAINS),
            ],
        )
        .hand(P0, &[props::COLORLESS_CREATURE.card])
        .actions(&[
            castable(ME, BEAR, true),
            ME.casts(props::COLORLESS_CREATURE.card),
            THEM.casts(CLOUDSHIFT),
            Resolve,
            castable(ME, BEAR, false),
        ]),
    CHAOS
        .titled("A player who takes Ian Malcolm has used the one cast of the turn already")
        .interaction(&[TREASON])
        .battlefield(P0, &[names::MOUNTAIN; 8])
        .hand(P0, &[TREASON])
        .actions(&[
            ME.casts(BEAR),
            Resolve,
            ME.casts(TREASON),
            ME.targets(IAN),
            Resolve,
            ME.controls(IAN, 1),
            castable(ME, ELK, false),
        ]),
    Scenario::new("The second card a player draws in a turn has them exile a card for others")
        .interaction(&[names::DIVINATION])
        .battlefield(
            P0,
            &[
                IAN,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[names::DIVINATION, props::COLORLESS_CREATURE.card])
        .library(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                props::COLORLESS_CREATURE.card,
                ELK,
                ELK,
            ],
        )
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(names::DIVINATION),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Exile, props::COLORLESS_CREATURE.card, 1),
            castable(ME, props::COLORLESS_CREATURE.card, false),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, MAIN),
            castable(THEM, props::COLORLESS_CREATURE.card, true),
        ]),
];

const FOREIGN_OF_THREE: &[Scenario] = &[POD
    .titled("Ian Malcolm lets each of two opponents cast one of his controller's cards")
    .interaction(&[ADELINE, URZA, REKI])
    .at(2, P1, MAIN)
    .permanents(P0, &[Permanent::new(IAN).exiled_with(&[BEAR, ELK])])
    .battlefield(P1, &[names::ISLAND; 6])
    .battlefield(P2, &[names::FOREST; 6])
    .library(P1, &[names::ISLAND; 4])
    .library(P2, &[names::FOREST; 4])
    .actions(&[
        Player(P1).casts(BEAR),
        Resolve,
        castable(Player(P1), ELK, false),
        advance_to(3, MAIN),
        Player(P2).casts(ELK),
        Resolve,
        Player(P1).controls(BEAR, 1),
        Player(P2).controls(ELK, 1),
    ])];

/// Player 0 can cast Aerial Extortionist, and player 1 has a creature and the lands to cast it again.
const EXTORTS: Scenario = Scenario::new("extorts")
    .battlefield(P0, &[names::PLAINS; 5])
    .hand(P0, &[EXTORTIONIST])
    .battlefield(
        P1,
        &[
            BEAR,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
        ],
    )
    .library(P0, &[names::PLAINS; 4])
    .library(P1, &[names::ISLAND; 4]);

const OWNERS_CAST: &[Scenario] = &[
    EXTORTS
        .titled("The owner of a card Aerial Extortionist exiled casts it, and its controller draws")
        .actions(&[
            ME.casts(EXTORTIONIST),
            Resolve,
            ME.target_count(1),
            ME.targets(BEAR),
            advance_to(2, MAIN),
            THEM.has(Zone::Exile, BEAR, 1),
            ME.has_cards(Zone::Hand, 0),
            THEM.casts(BEAR),
            stack(2),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            Resolve,
            THEM.controls(BEAR, 1),
        ]),
    EXTORTS
        .titled("Aerial Extortionist's controller may choose no target")
        .actions(&[
            ME.casts(EXTORTIONIST),
            Resolve,
            ME.target_count(0),
            THEM.controls(BEAR, 1),
        ]),
    EXTORTS
        .titled("The owner, not the player who had control, casts what Aerial Extortionist exiled")
        .interaction(&[TREASON])
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[EXTORTIONIST, TREASON, props::COLORLESS_CREATURE.card])
        .actions(&[
            ME.casts(TREASON),
            Resolve,
            ME.controls(BEAR, 1),
            ME.casts(EXTORTIONIST),
            Resolve,
            ME.target_count(1),
            ME.targets(BEAR),
            castable(ME, BEAR, false),
            advance_to(2, MAIN),
            castable(THEM, BEAR, true),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (LEONIN, REVEALED),
    (LEONIN, REVEALED_OF_THREE),
    (IAN, FOREIGN),
    (IAN, FOREIGN_OF_THREE),
    (EXTORTIONIST, OWNERS_CAST),
];
