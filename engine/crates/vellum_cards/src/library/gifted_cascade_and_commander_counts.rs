//! Cascade that a static ability gives to spells with a mana value up to an amount
//! ([`vellum_card::Governed::GrantCastAbility`]), cascade for the next creature or noncreature
//! spell ([`vellum_card::KeywordEffect::NextSpellCascade`]), counters for each cast of a commander
//! ([`vellum_card::Amount::CommanderCasts`]) and convoke for multicolored spells
//! ([`vellum_card::Governed::GrantPayment`]).

use vellum_card::{Colors, CounterKind, TurnStep};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{GameFormat, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack};

use crate::names;

const ABADDON: &str = names::ABADDON_THE_DESPOILER;
const APOSTLE: &str = names::DARK_APOSTLE;
const PIPER: &str = names::SLOPPITY_BILEPIPER;
const SWARMLORD: &str = names::THE_SWARMLORD;
const WAYFARER: &str = names::FALLAJI_WAYFARER;

const BOLT: &str = names::LIGHTNING_BOLT;
const UNSUMMON: &str = names::UNSUMMON;
const SHOCK: &str = names::SHOCK;
const HELIX: &str = names::LIGHTNING_HELIX;
const BLADE: &str = names::DOOM_BLADE;
const BEARS: &str = names::GRIZZLY_BEARS;
const LIONS: &str = names::SAVANNAH_LIONS;
const ANGEL: &str = names::SERRA_ANGEL;
const DRAGON: &str = names::SHIVAN_DRAGON;
const DIVINATION: &str = names::DIVINATION;
const URZA: &str = names::URZA_LORD_HIGH_ARTIFICER;
const REKI: &str = names::REKI_THE_HISTORY_OF_KAMIGAWA;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

const DESPOILER: &[Scenario] = &[
    // Lions cast by cascade is cast from exile, not from the hand, so it has no cascade.
    Scenario::new("a spell with mana value up to the life opponents lost has cascade")
        .interaction(&[BOLT, LIONS])
        .battlefield(P0, &[ABADDON, MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[BOLT, BEARS])
        .library(P0, &[PLAINS, LIONS, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            ME.casts(BEARS),
            stack(2),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, LIONS),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(LIONS, 1),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("cascade still resolves after Abaddon has left in response")
        .interaction(&[BOLT, UNSUMMON, LIONS])
        .battlefield(P0, &[ABADDON, MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[BOLT, BEARS])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[UNSUMMON])
        .library(P0, &[PLAINS, LIONS, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(BEARS),
            stack(2),
            THEM.casts(UNSUMMON),
            ME.has(Zone::Hand, ABADDON, 1),
            ME.chooses(DecisionKind::CastOffer, LIONS),
            Resolve,
            Resolve,
            ME.controls(LIONS, 1),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("a spell with a greater mana value than the life lost has no cascade")
        .interaction(&[BOLT, DRAGON])
        .battlefield(
            P0,
            &[
                ABADDON, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[BOLT, DRAGON])
        .library(P0, &[LIONS, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(DRAGON),
            stack(1),
            Resolve,
            ME.controls(DRAGON, 1),
        ]),
    Scenario::new("with no life lost there is no cascade")
        .interaction(&[LIONS])
        .battlefield(P0, &[ABADDON, FOREST, FOREST])
        .hand(P0, &[BEARS])
        .library(P0, &[LIONS, ISLAND])
        .actions(&[ME.casts(BEARS), stack(1), Resolve, ME.controls(BEARS, 1)]),
    Scenario::new("there is no cascade on an opponent's turn")
        .interaction(&[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ABADDON, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[LIONS, ISLAND])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(THEM),
            Resolve,
            THEM.passes(),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(14),
        ]),
    Scenario::new("the life two opponents lost is added together")
        .interaction(&[BOLT, SHOCK, ANGEL, URZA, REKI])
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[ABADDON])
        .command_zone(P1, &[URZA])
        .command_zone(P2, &[REKI])
        .battlefield(P0, &[ABADDON, MOUNTAIN, MOUNTAIN, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[BOLT, SHOCK, ANGEL])
        .library(P0, &[PLAINS, LIONS, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .library(P2, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(Player(P1)),
            Resolve,
            ME.casts(SHOCK),
            ME.targets_player(Player(P2)),
            stack(2),
            Resolve,
            Resolve,
            ME.casts(ANGEL),
            stack(2),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, LIONS),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(LIONS, 1),
            ME.controls(ANGEL, 1),
        ]),
];

const GIFT: &[Scenario] = &[
    // The creature spell cast first doesn't take the cascade.
    Scenario::new("the next noncreature spell has cascade")
        .interaction(&[BOLT, DIVINATION])
        .battlefield(
            P0,
            &[APOSTLE, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, FOREST, ISLAND, ISLAND, ISLAND],
        )
        .hand(P0, &[BEARS, DIVINATION])
        .library(P0, &[PLAINS, BOLT, ISLAND, ISLAND])
        .actions(&[
            ME.activates(APOSTLE, 0),
            Resolve,
            ME.casts(BEARS),
            stack(1),
            Resolve,
            ME.casts(DIVINATION),
            stack(2),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            THEM.life(17),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
        ]),
    // Each instance of cascade casts a spell of its own.
    Scenario::new("two activations give the next noncreature spell cascade twice")
        .interaction(&[BOLT, DIVINATION])
        .battlefield(
            P0,
            &[
                APOSTLE, APOSTLE, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[DIVINATION])
        .library(P0, &[BOLT, BOLT, ISLAND, ISLAND])
        .actions(&[
            ME.activates(APOSTLE, 0),
            Resolve,
            ME.activates(APOSTLE, 0),
            Resolve,
            ME.casts(DIVINATION),
            stack(3),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
        ]),
];

const GUTPIPES: &[Scenario] = &[
    Scenario::new("the next creature spell has cascade, and a noncreature spell keeps it waiting")
        .interaction(&[BOLT, LIONS])
        .battlefield(P0, &[PIPER, SWAMP, SWAMP, MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[BOLT, BEARS])
        .library(P0, &[PLAINS, LIONS, ISLAND])
        .actions(&[
            ME.activates(PIPER, 0),
            ME.has(Zone::Graveyard, PIPER, 1),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            ME.casts(BEARS),
            stack(2),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, LIONS),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(LIONS, 1),
            ME.controls(BEARS, 1),
        ]),
];

const SWARM: &[Scenario] = &[
    // The cast that puts it onto the stack from the command zone counts too.
    Scenario::new("The Swarmlord enters with two counters for each commander cast")
        .interaction(&[URZA])
        .format(GameFormat::Commander)
        .commander_casts(P0, 1)
        .command_zone(P0, &[SWARMLORD])
        .command_zone(P1, &[URZA])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN,
            ],
        )
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(SWARMLORD),
            Resolve,
            ME.counters(SWARMLORD, CounterKind::PlusOne, 4),
        ]),
    Scenario::new("The Swarmlord enters with no counters before any commander cast")
        .battlefield(P0, &[FOREST, FOREST, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SWARMLORD])
        .actions(&[
            ME.casts(SWARMLORD),
            Resolve,
            ME.counters(SWARMLORD, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("a creature of yours with a counter dying draws a card")
        .interaction(&[BOLT])
        .permanents(P0, &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 1)])
        .battlefield(P0, &[SWARMLORD, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("a creature with no counter, or an opponent's, draws nothing")
        .interaction(&[BOLT, LIONS])
        .battlefield(P0, &[SWARMLORD, BEARS, MOUNTAIN, MOUNTAIN])
        .permanents(P1, &[Permanent::new(LIONS).counters(CounterKind::PlusOne, 1)])
        .hand(P0, &[BOLT, BOLT])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            stack(0),
            ME.casts(BOLT),
            ME.targets(LIONS),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

const WAYFARING: &[Scenario] = &[
    // The Lions pay {W}, and the Wayfarer, which is every color, pays {R}.
    Scenario::new("a multicolored spell is paid for by tapping creatures")
        .interaction(&[HELIX, LIONS])
        .battlefield(P0, &[WAYFARER, LIONS])
        .hand(P0, &[HELIX])
        .actions(&[
            ME.casts(HELIX),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::ManaPayment, WAYFARER),
            ME.tapped(WAYFARER, 1),
            ME.tapped(LIONS, 1),
            Resolve,
            THEM.life(17),
        ]),
    // Playing the Forest or passing: the Bolt can't be cast.
    Scenario::new("a spell of one color is not paid for by tapping creatures")
        .interaction(&[BOLT])
        .battlefield(P0, &[WAYFARER, BEARS])
        .hand(P0, &[BOLT, FOREST])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    Scenario::new("Fallaji Wayfarer is all colors, so Doom Blade can't target it")
        .interaction(&[BLADE])
        .battlefield(P0, &[WAYFARER, BEARS, SWAMP, SWAMP])
        .hand(P0, &[BLADE])
        .actions(&[
            ME.colored(Zone::Battlefield, WAYFARER, Colors::ALL),
            ME.casts(BLADE),
            Resolve,
            ME.controls(WAYFARER, 1),
            ME.controls(BEARS, 0),
        ]),
];

pub const BY_CARD: &[(&str, &[Scenario])] = &[
    (ABADDON, DESPOILER),
    (APOSTLE, GIFT),
    (PIPER, GUTPIPES),
    (SWARMLORD, SWARM),
    (WAYFARER, WAYFARING),
];
