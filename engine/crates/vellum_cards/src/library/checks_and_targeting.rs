//! What a sacrificed creature was, a sacrifice or mana as an ability resolves, a target bound by
//! what a "when you do" ability carries, a second target of the same player, mana of the
//! colors among graveyard cards, and a trigger on a player becoming a target (see CR 608.2h,
//! CR 118.12, CR 603.12, CR 115.1 and CR 603.2c).

use vellum_engine::card::ManaColor;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const GRIMA: &str = names::GRIMA_WORMTONGUE;
const END: &str = names::NASTY_END;
const HOBBIT: &str = names::NIMBLE_HOBBIT;
const SARUMAN: &str = names::SARUMAN_OF_MANY_COLORS;
const GRISHNAKH: &str = names::GRISHNAKH_BRASH_INSTIGATOR;
const BREAKING: &str = names::BREAKING_OF_THE_FELLOWSHIP;
const HAVENS: &str = names::THE_GREY_HAVENS;
const ISAMARU: &str = names::ISAMARU_HOUND_OF_KONDA;
const COOKIE: &str = names::TOUGH_COOKIE;
const BOLT: &str = names::LIGHTNING_BOLT;
const COUNTER: &str = names::COUNTERSPELL;
const BEAR: &str = props::VANILLA.card;
const AMULET: &str = names::AMULET_OF_SAFEKEEPING;
const ULTIMATUM: &str = names::INSPIRED_ULTIMATUM;
const FODDER: &str = names::DRAGON_FODDER;
const GOBLIN: &str = "Goblin Token";
const ARMY: &str = "Orc Army Token";

pub const LEGENDARY_SACRIFICES: &[Scenario] =
    &[
        Scenario::new("sacrificing a legendary creature to Gríma amasses Orcs")
            .interaction(&[ISAMARU])
            .battlefield(P0, &[GRIMA, ISAMARU, BEAR])
            .actions(&[
                ME.activates(GRIMA, 1),
                ME.targets_player(THEM),
                ME.picks(ISAMARU),
                Resolve,
                THEM.life(19),
                ME.counters(ARMY, CounterKind::PlusOne, 2),
            ]),
    ];

pub const LEGENDARY_ENDS: &[Scenario] =
    &[
        Scenario::new("Nasty End draws three for a legendary creature")
            .interaction(&[ISAMARU])
            .hand(P0, &[END])
            .library(P0, &[names::ISLAND; 4])
            .battlefield(P0, &[ISAMARU, names::SWAMP, names::SWAMP])
            .actions(&[ME.casts(END), Resolve, ME.has(Zone::Hand, names::ISLAND, 3)]),
    ];

pub const SACRIFICE_OR_MANA: &[Scenario] = &[
    Scenario::new("Nimble Hobbit sacrifices a Food and taps a creature")
        .interaction(&[COOKIE])
        .battlefield(P0, &[HOBBIT, COOKIE])
        .battlefield(P1, &[BEAR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(HOBBIT),
            ME.done_attacking(),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            Resolve,
            ME.has(Zone::Graveyard, COOKIE, 1),
            THEM.tapped(BEAR, 1),
        ]),
    Scenario::new("Nimble Hobbit pays mana and keeps the Food")
        .interaction(&[COOKIE])
        .battlefield(
            P0,
            &[HOBBIT, COOKIE, names::PLAINS, names::PLAINS, names::PLAINS],
        )
        .battlefield(P1, &[BEAR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(HOBBIT),
            ME.done_attacking(),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            ME.controls(COOKIE, 1),
            ME.tapped(names::PLAINS, 3),
            THEM.tapped(BEAR, 1),
        ]),
];

pub const CARRIED_BOUNDS: &[Scenario] = &[
    Scenario::new("Grishnákh takes a creature no stronger than the amassed Army")
        .interaction(&[ISAMARU])
        .hand(P0, &[GRISHNAKH])
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .battlefield(P1, &[BEAR, ISAMARU])
        .actions(&[
            ME.casts(GRISHNAKH),
            Resolve,
            Resolve,
            Resolve,
            ME.controls(BEAR, 1),
            THEM.controls(ISAMARU, 1),
        ]),
    Scenario::new("the amassed Army's last power still counts once it has died")
        .interaction(&[BOLT, ISAMARU])
        .hand(P0, &[GRISHNAKH])
        .hand(P1, &[BOLT])
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .battlefield(P1, &[BEAR, ISAMARU, names::MOUNTAIN])
        .actions(&[
            ME.casts(GRISHNAKH),
            Resolve,
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(ARMY),
            Resolve,
            ME.controls(BEAR, 1),
        ]),
];

pub const CARRIED_MANA_VALUES: &[Scenario] = &[
    Scenario::new("Saruman exiles a card of no more than that spell's mana value and casts a copy")
        .interaction(&[BOLT, ISAMARU])
        .hand(P0, &[BOLT, ISAMARU])
        .battlefield(P0, &[SARUMAN, names::MOUNTAIN, names::PLAINS])
        .graveyard(P1, &[BOLT])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(ISAMARU),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, names::ISLAND, 2),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(14),
            THEM.has(Zone::Exile, BOLT, 1),
        ]),
    Scenario::new("a countered second spell still bounds what Saruman exiles by its mana value")
        .interaction(&[BOLT, ISAMARU])
        .hand(P0, &[BOLT, ISAMARU])
        .hand(P1, &[COUNTER])
        .battlefield(P0, &[SARUMAN, names::MOUNTAIN, names::PLAINS])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .graveyard(P1, &[BOLT])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(ISAMARU),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            THEM.casts(COUNTER),
            Resolve,
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
];

pub const SAME_PLAYER: &[Scenario] =
    &[
        Scenario::new(
            "Breaking of the Fellowship has a creature damage its controller's other one",
        )
        .interaction(&[ISAMARU])
        .hand(P0, &[BREAKING])
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
        .battlefield(P1, &[ISAMARU, BEAR])
        .actions(&[
            ME.casts(BREAKING),
            ME.targets(ISAMARU),
            Resolve,
            THEM.has(Zone::Graveyard, BEAR, 1),
            THEM.controls(ISAMARU, 1),
        ]),
    ];

pub const GRAVEYARD_MANA: &[Scenario] = &[Scenario::new(
    "The Grey Havens makes the color of a legendary creature card in your graveyard",
)
.interaction(&[ISAMARU])
.battlefield(P0, &[HAVENS])
.graveyard(P0, &[ISAMARU])
.actions(&[ME.activates(HAVENS, 2), ME.mana(ManaColor::White, 1)])];

pub const PLAYER_TARGETED: &[Scenario] = &[
    Scenario::new("Amulet of Safekeeping counters a spell whose controller declines to pay")
        .interaction(&[BOLT])
        .battlefield(P0, &[AMULET])
        .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            stack(2),
            Resolve,
            THEM.no(),
            stack(0),
            ME.life(20),
        ]),
    Scenario::new("paying {1} for Amulet of Safekeeping lets the spell resolve")
        .interaction(&[BOLT])
        .battlefield(P0, &[AMULET])
        .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            THEM.yes(),
            THEM.tapped(names::MOUNTAIN, 2),
            Resolve,
            ME.life(17),
        ]),
    // With no mana left there is nothing to ask.
    Scenario::new("Amulet of Safekeeping counters a spell whose controller cannot pay")
        .interaction(&[BOLT])
        .battlefield(P0, &[AMULET])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            stack(0),
            ME.life(20),
        ]),
    Scenario::new("Amulet of Safekeeping ignores a spell that targets only your permanent")
        .interaction(&[BOLT])
        .battlefield(P0, &[AMULET, BEAR])
        .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(BEAR),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, BEAR, 1),
        ]),
    Scenario::new("Amulet of Safekeeping ignores your own spell that targets you")
        .interaction(&[BOLT])
        .battlefield(P0, &[AMULET, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            stack(1),
            Resolve,
            ME.life(17),
        ]),
    // Each of its two instances of "target" names the same player, who becomes the target once.
    Scenario::new("Amulet of Safekeeping triggers once for a spell that targets you twice")
        .interaction(&[ULTIMATUM])
        .battlefield(P0, &[AMULET])
        .battlefield(
            P1,
            &[
                names::ISLAND,
                names::ISLAND,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P1, &[ULTIMATUM])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(ULTIMATUM),
            THEM.targets_player(ME),
            THEM.targets_player(ME),
            stack(2),
            Resolve,
            stack(0),
            ME.life(20),
        ]),
    // Of two opponents, the one who cast the spell is asked, on the other's turn too. A spell
    // that targets the other opponent is nothing to the Amulet.
    Scenario::new("Amulet of Safekeeping asks whichever opponent controls the spell to pay")
        .seats(3)
        .interaction(&[BOLT])
        .battlefield(P0, &[AMULET])
        .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN])
        .battlefield(P2, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .hand(P2, &[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(Player(P2)),
            stack(1),
            Resolve,
            Player(P2).life(17),
            THEM.passes(),
            Player(P2).casts(BOLT),
            Player(P2).targets_player(ME),
            stack(2),
            Resolve,
            Player(P2).yes(),
            Player(P2).tapped(names::MOUNTAIN, 2),
            Resolve,
            ME.life(17),
        ]),
    Scenario::new("Amulet of Safekeeping shrinks every player's creature tokens alone")
        .interaction(&[FODDER])
        .battlefield(P0, &[AMULET, names::MOUNTAIN, names::MOUNTAIN])
        .battlefield(P1, &[BEAR, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[FODDER])
        .hand(P1, &[FODDER])
        .actions(&[
            ME.casts(FODDER),
            Resolve,
            ME.token_pt(GOBLIN, 0, 1),
            THEM.pt(BEAR, 2, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(FODDER),
            Resolve,
            THEM.token_pt(GOBLIN, 0, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GRIMA, LEGENDARY_SACRIFICES),
    (END, LEGENDARY_ENDS),
    (HOBBIT, SACRIFICE_OR_MANA),
    (SARUMAN, CARRIED_MANA_VALUES),
    (GRISHNAKH, CARRIED_BOUNDS),
    (BREAKING, SAME_PLAYER),
    (HAVENS, GRAVEYARD_MANA),
    (AMULET, PLAYER_TARGETED),
];
