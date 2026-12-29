//! Sums of two amounts, power and toughness changes past the small layout's numbers, doubling
//! and tripling, a static ability on its own permanent and a group, and a copy with another
//! creature type.
//!
//! The numbers of a game are read as the effect that uses them applies ([CR 608.2h]): "If an
//! effect requires information from the game (such as the number of creatures on the
//! battlefield), the answer is determined only once, when the effect is applied."
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_card::{Colors, DecisionKind, Subtype};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{GameFormat, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{Action, ME, Pick, Player, Resolve, THEM, advance_to, wins};

use crate::{names, props};

const SLASH: &str = names::SLASH_OF_LIGHT;
const CID: &str = names::CID_TIMELESS_ARTIFICER;
const CACTUAR: &str = names::JUMBO_CACTUAR;
const OVERKILL: &str = names::OVERKILL;
const LIMIT_BREAK: &str = names::TIFAS_LIMIT_BREAK;
const YUNA: &str = names::YUNA_HOPE_OF_SPIRA;
const ARDYN: &str = names::ARDYN_THE_USURPER;
const DION: &str = names::DION_BAHAMUTS_DOMINANT;
/// An Equipment creature.
const BLADES: &str = names::LIZARD_BLADES;
/// An enchantment creature, 0/5.
const RAM: &str = names::NYX_FLEECE_RAM;
const WRESTLER: &str = names::COGWORK_WRESTLER;
const BEARS: &str = props::GREEN_CREATURE.card;
const SCIMITAR: &str = props::EQUIPMENT.card;
/// An artifact creature, 0/2.
const THOPTER: &str = props::COLORLESS_CREATURE.card;

const fn tier(n: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n })
}

/// "The number of creatures you control plus the number of Equipment you control": three
/// creatures and two Equipment, one of which is a creature and counts in both numbers. An
/// opponent's permanents count for nothing. Cid has 4 toughness, so one less would not kill it.
const SUM: &[Scenario] = &[
    Scenario::new("Slash of Light counts an Equipment creature twice")
        .interaction(&[BLADES, CID])
        .hand(P0, &[SLASH])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, BLADES, BEARS, SCIMITAR])
        .battlefield(P1, &[CID, SCIMITAR, BEARS])
        .actions(&[
            ME.casts(SLASH),
            ME.targets(CID),
            Resolve,
            THEM.controls(CID, 0),
        ]),
    Scenario::new("Slash of Light deals 3 damage with one Equipment creature and one Equipment")
        .interaction(&[BLADES, CID])
        .hand(P0, &[SLASH])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, BLADES, SCIMITAR])
        .battlefield(P1, &[CID])
        .actions(&[
            ME.casts(SLASH),
            ME.targets(CID),
            Resolve,
            THEM.controls(CID, 1),
        ]),
];

/// "+1/+1 for each Artificer you control and each Artificer card in your graveyard", read by a
/// static ability as its layer applies. Cid is no artifact creature and no Hero, and gets nothing.
const SUM_IN_A_LAYER: &[Scenario] =
    &[
        Scenario::new("Cid counts the Artificers on your battlefield and in your graveyard")
            .interaction(&[names::AMATEUR_HERO])
            .battlefield(P0, &[CID, THOPTER, names::AMATEUR_HERO, BEARS])
            .graveyard(P0, &[CID, CID, BEARS])
            .battlefield(P1, &[THOPTER])
            .graveyard(P1, &[CID])
            .actions(&[
                ME.pt(THOPTER, 3, 5),
                ME.pt(names::AMATEUR_HERO, 6, 6),
                ME.pt(CID, 4, 4),
                ME.pt(BEARS, 2, 2),
                THEM.pt(THOPTER, 0, 2),
            ]),
    ];

/// "+9999/+0", past what the small layout holds: neither the change nor the damage wraps.
const LARGE: &[Scenario] = &[
    Scenario::new("Two Jumbo Cactuars deal 10000 damage each")
        .battlefield(P0, &[CACTUAR, CACTUAR])
        .life(P1, 30_000)
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CACTUAR),
            ME.attacks_with(CACTUAR),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(10_000),
        ]),
    Scenario::new("Jumbo Cactuar's power doubles to 20000")
        .interaction(&[LIMIT_BREAK])
        .hand(P0, &[LIMIT_BREAK])
        .battlefield(P0, &[CACTUAR, names::FOREST, names::FOREST, names::FOREST])
        .life(P1, 30_000)
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CACTUAR),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve,
            ME.casts(LIMIT_BREAK),
            tier(1),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(10_000),
        ]),
];

/// "-0/-9999": the creature dies whatever its toughness.
const SHRINKS: &[Scenario] =
    &[
        Scenario::new("Overkill kills Jumbo Cactuar through its 7 toughness")
            .interaction(&[CACTUAR])
            .hand(P0, &[OVERKILL])
            .battlefield(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
            .battlefield(P1, &[CACTUAR])
            .actions(&[
                ME.casts(OVERKILL),
                Resolve,
                THEM.controls(CACTUAR, 0),
                THEM.has(Zone::Graveyard, CACTUAR, 1),
            ]),
    ];

/// Doubling and tripling add to the numbers as the spell resolves. A power below 0 falls
/// further ([CR 701.10c]): "the creature gets -X/-0, where X is the difference between 0 and its
/// power."
///
/// [CR 701.10c]: https://yawgatog.com/resources/magic-rules/#R70110c
const MULTIPLIES: &[Scenario] = &[
    Scenario::new("Meteor Strikes doubles power and toughness")
        .hand(P0, &[LIMIT_BREAK])
        .battlefield(P0, &[names::FOREST, names::FOREST, names::FOREST, RAM])
        .interaction(&[RAM])
        .actions(&[ME.casts(LIMIT_BREAK), tier(1), Resolve, ME.pt(RAM, 0, 10)]),
    Scenario::new("Final Heaven triples power and toughness")
        .hand(P0, &[LIMIT_BREAK])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                BEARS,
            ],
        )
        .actions(&[ME.casts(LIMIT_BREAK), tier(2), Resolve, ME.pt(BEARS, 6, 6)]),
    Scenario::new("Doubling a power below 0 lowers it")
        .interaction(&[WRESTLER])
        .hand(P0, &[LIMIT_BREAK, WRESTLER])
        .battlefield(
            P0,
            &[names::FOREST, names::FOREST, names::FOREST, names::ISLAND],
        )
        .battlefield(P1, &[THOPTER])
        .actions(&[
            ME.casts(WRESTLER),
            Resolve,
            Resolve,
            THEM.pt(THOPTER, -2, 2),
            ME.casts(LIMIT_BREAK),
            tier(1),
            ME.targets(THOPTER),
            Resolve,
            THEM.pt(THOPTER, -4, 4),
        ]),
];

/// "Yuna and enchantment creatures you control have trample, lifelink, and ward {2}" during your
/// turn: Yuna is no enchantment, and has them.
const THIS_AND_THOSE: &[Scenario] = &[
    Scenario::new("Yuna has lifelink on your turn")
        .battlefield(P0, &[YUNA])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(YUNA),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.life(23),
        ]),
    Scenario::new("Yuna gives nothing to a creature that is no enchantment")
        .battlefield(P0, &[YUNA, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.life(20),
        ]),
    Scenario::new("Yuna has ward once while she is an enchantment too")
        .interaction(&[names::ENCHANTED_EVENING])
        .battlefield(P0, &[YUNA, names::ENCHANTED_EVENING])
        .hand(P1, &[props::REMOVAL.card])
        .battlefield(P1, &[names::ISLAND; 5])
        .actions(&[
            THEM.casts(props::REMOVAL.card),
            THEM.targets(YUNA),
            // Paying {2} once uses the last mana: a second ward would counter the spell.
            THEM.yes(),
            Resolve,
            ME.controls(YUNA, 0),
            ME.has(Zone::Hand, YUNA, 1),
        ]),
];

/// "During your turn, Dion and other Knights you control have flying."
const THIS_AND_OTHERS: &[Scenario] = &[Scenario::new("Dion flies over a creature on your turn")
    .battlefield(P0, &[DION])
    .battlefield(P1, &[BEARS])
    .life(P1, 3)
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(DION),
        wins(ME),
    ])];

/// "Except it's a 5/5 black Demon", with no "in addition to its other types": the copy of a Bear
/// is a Demon and no Bear ([CR 205.1a]): "the new subtype(s) replaces any existing subtypes from
/// the appropriate set".
///
/// [CR 205.1a]: https://yawgatog.com/resources/magic-rules/#R2051a
const COPY_OF_A_TYPE: &[Scenario] =
    &[
        Scenario::new("Ardyn's copy of a Bear is a 5/5 black Demon and no Bear")
            .battlefield(P0, &[ARDYN])
            .graveyard(P1, &[BEARS])
            .actions(&[
                ME.target_count(1),
                Resolve,
                ME.token_pt(BEARS, 5, 5),
                ME.has_subtype(BEARS, Subtype::Demon, true),
                ME.has_subtype(BEARS, Subtype::Bear, false),
                ME.colored(Zone::Battlefield, BEARS, Colors::BLACK),
            ]),
    ];

const CELLARSPAWN: &str = names::ANCIENT_CELLARSPAWN;
const DEVOURER: &str = names::SHRIEKWOOD_DEVOURER;
const CHAUFFEUR: &str = names::BOSSS_CHAUFFEUR;
const BLACK_VISE: &str = names::BLACK_VISE;
const THE_RACK: &str = names::THE_RACK;
const CITIZEN: &str = "Citizen Token";

/// Discount applies once across Demon, Horror and Nightmare; mana spent is compared to mana value
/// (including X) and carried even when the triggering spell leaves the stack before resolution.
const MANA_SPENT_DIFFERENCE: &[Scenario] = &[
    Scenario::new(
        "Ancient Cellarspawn discounts a Nightmare Horror once and drains the difference",
    )
    .interaction(&[names::VOID_BECKONER])
    .battlefield(
        P0,
        &[
            CELLARSPAWN,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
        ],
    )
    .hand(P0, &[names::VOID_BECKONER])
    .actions(&[
        ME.casts(names::VOID_BECKONER),
        Resolve,
        THEM.life(19),
        Resolve,
        ME.controls(names::VOID_BECKONER, 1),
    ]),
    Scenario::new(
        "Ancient Cellarspawn counts X and still drains when the triggering spell is countered",
    )
    .interaction(&[names::GOBLIN_ANARCHOMANCER, names::BLAZE])
    .battlefield(
        P0,
        &[
            CELLARSPAWN,
            names::GOBLIN_ANARCHOMANCER,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
        ],
    )
    .battlefield(P1, &[names::ISLAND, names::ISLAND])
    .hand(P0, &[names::BLAZE])
    .hand(P1, &[names::COUNTERSPELL])
    .actions(&[
        ME.casts(names::BLAZE),
        ME.x(3),
        ME.targets_player(THEM),
        THEM.casts(names::COUNTERSPELL),
        Resolve,
        ME.has(Zone::Graveyard, names::BLAZE, 1),
        THEM.life(19),
    ]),
];

/// Greatest power among the declared attackers bounds how many lands may be untapped.
const ATTACKER_POWER_UNTAP: &[Scenario] = &[Scenario::new(
    "Shriekwood Devourer untaps up to the greatest power among declared attackers",
)
.permanents(
    P0,
    &[
        Permanent::new(DEVOURER),
        Permanent::new(BEARS),
        Permanent::new(THOPTER),
        Permanent::new(names::FOREST).tapped(),
        Permanent::new(names::FOREST).tapped(),
        Permanent::new(names::FOREST).tapped(),
    ],
)
.actions(&[
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(BEARS),
    ME.attacks_with(THOPTER),
    ME.done_attacking(),
    ME.chooses(DecisionKind::ChooseUpTo, names::FOREST),
    ME.chooses(DecisionKind::ChooseUpTo, names::FOREST),
    ME.tapped(names::FOREST, 1),
])];

/// Enters with one plus the number of other creatures already on the battlefield (not counting
/// simultaneous entrants), triggers Alliance on another entering creature, and uses its last
/// counter count on death.
const ENTERS_WITH_PLUS_ONE: &[Scenario] = &[Scenario::new(
    "Boss's Chauffeur ignores simultaneous entrants and uses last counters on death",
)
.interaction(&[names::REVEILLARK, names::MURDER])
.battlefield(
    P0,
    &[names::REVEILLARK, names::SWAMP, names::SWAMP, names::SWAMP],
)
.graveyard(P0, &[CHAUFFEUR, BEARS])
.battlefield(P1, &[names::SWAMP, names::SWAMP, names::SWAMP])
.hand(P0, &[names::MURDER])
.hand(P1, &[names::MURDER])
.actions(&[
    ME.casts(names::MURDER),
    THEM.passes(),
    ME.target_count(2),
    ME.targets(CHAUFFEUR),
    THEM.passes(),
    // Alliance trigger is on the stack.
    THEM.passes(),
    // Enters with 1 counter (not counting simultaneous Bears) + 1 from Alliance = 2/2.
    ME.pt(CHAUFFEUR, 2, 2),
    THEM.casts(names::MURDER),
    THEM.targets(CHAUFFEUR),
    Resolve,
    ME.controls(CITIZEN, 2),
])];

/// Chosen opponent upkeep trigger: hand size minus four, floored at zero, and stops firing once
/// the chosen opponent leaves the game.
const CHOSEN_UPKEEP_VISE: &[Scenario] = &[
    Scenario::new("Black Vise deals hand size minus four on the chosen opponent's upkeep")
        .battlefield(P0, &[names::PLAINS])
        .hand(P0, &[BLACK_VISE])
        .hand(
            P1,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .library(P1, &[names::PLAINS])
        .actions(&[
            ME.casts(BLACK_VISE),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.life(18),
        ]),
    Scenario::new("Black Vise deals no damage to an empty hand")
        .battlefield(P0, &[names::PLAINS])
        .hand(P0, &[BLACK_VISE])
        .library(P1, &[names::PLAINS])
        .actions(&[
            ME.casts(BLACK_VISE),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.life(20),
        ]),
    Scenario::new("Black Vise stops triggering after the chosen opponent leaves the game")
        .interaction(&[
            names::LIGHTNING_BOLT,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .life(P1, 3)
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[BLACK_VISE, names::LIGHTNING_BOLT])
        .hand(
            P2,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .library(P0, &[names::PLAINS, names::PLAINS])
        .library(P1, &[names::PLAINS, names::PLAINS])
        .library(P2, &[names::PLAINS, names::PLAINS])
        .actions(&[
            Player(P0).casts(BLACK_VISE),
            Resolve,
            Player(P0).chooses_player(Player(P1)),
            Player(P0).casts(names::LIGHTNING_BOLT),
            Player(P0).targets_player(Player(P1)),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            Player(P2).life(40),
            Player(P0).life(40),
        ]),
];

/// Chosen opponent upkeep trigger: three minus hand size, floored at zero.
const CHOSEN_UPKEEP_RACK: &[Scenario] = &[
    Scenario::new("The Rack deals three minus hand size on an empty hand")
        .battlefield(P0, &[names::PLAINS])
        .hand(P0, &[THE_RACK])
        .library(P1, &[names::PLAINS])
        .actions(&[
            ME.casts(THE_RACK),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.life(17),
        ]),
    Scenario::new("The Rack deals no damage to a full hand")
        .battlefield(P0, &[names::PLAINS])
        .hand(P0, &[THE_RACK])
        .hand(
            P1,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .library(P1, &[names::PLAINS])
        .actions(&[
            ME.casts(THE_RACK),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.life(20),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SLASH, SUM),
    (CID, SUM_IN_A_LAYER),
    (CACTUAR, LARGE),
    (OVERKILL, SHRINKS),
    (LIMIT_BREAK, MULTIPLIES),
    (YUNA, THIS_AND_THOSE),
    (DION, THIS_AND_OTHERS),
    (ARDYN, COPY_OF_A_TYPE),
    (CELLARSPAWN, MANA_SPENT_DIFFERENCE),
    (DEVOURER, ATTACKER_POWER_UNTAP),
    (CHAUFFEUR, ENTERS_WITH_PLUS_ONE),
    (BLACK_VISE, CHOSEN_UPKEEP_VISE),
    (THE_RACK, CHOSEN_UPKEEP_RACK),
];
