//! Interactions between effects from different cards.

use vellum_card::{Colors, CounterKind, ManaColor, Subtype, Zone};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names::{
    AUSTERE_COMMAND, CHAINS_OF_MEPHISTOPHELES, DAMPING_SPHERE, DEAFENING_CLARION, DIVINATION,
    DRESS_DOWN, FOREST, HALL_OF_TRIUMPH, ISLAND, JACE_VRYNS_PRODIGY, LEDGER_SHREDDER,
    LIGHTNING_BOLT, MAGUS_OF_THE_MOON, MANA_REFLECTION, MEMORIAL_TO_WAR, MEMORY_LAPSE,
    METALLURGEON, MOLDERVINE_CLOAK, MOUNTAIN, PAINTERS_SERVANT, PLAINS, PONDER, SHOW_AND_TELL,
    SLIMEFOOT_THE_STOWAWAY, SLIP_OUT_THE_BACK, URZAS_SAGA,
};
use crate::props;

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SHOW_AND_TELL, &[HALL]),
    (DIVINATION, &[DREDGE]),
    (MEMORY_LAPSE, &[LAPSE]),
    (MEMORIAL_TO_WAR, &[SPHERE]),
    (AUSTERE_COMMAND, &[REGENERATION]),
    (SLIP_OUT_THE_BACK, &[CONNIVE]),
    (MAGUS_OF_THE_MOON, &[CHAPTERS]),
    (PAINTERS_SERVANT, &[LAYERS]),
    (DEAFENING_CLARION, &[LIFELINK]),
];

pub(crate) const HALL: Scenario =
    Scenario::new("Hall of Triumph chooses a color after both Show and Tell selections")
        .interaction(&[HALL_OF_TRIUMPH])
        .hand(P0, &[SHOW_AND_TELL, FOREST, MOUNTAIN])
        .battlefield(P0, &[ISLAND; 3])
        .hand(P1, &[HALL_OF_TRIUMPH])
        .actions(&[
            ME.casts(SHOW_AND_TELL),
            ME.picks_up_to(FOREST),
            THEM.picks_up_to(HALL_OF_TRIUMPH),
            THEM.chooses_color(Colors::GREEN),
            ME.controls(FOREST, 1),
            THEM.controls(HALL_OF_TRIUMPH, 1),
        ]);

// The first draw returns the Cloak without a discard. Chains replaces the second draw,
// and the discarded Cloak can replace the draw that Chains instructs the player to make.
const DREDGE: Scenario = Scenario::new("Divination can dredge the same Cloak twice through Chains")
    .interaction(&[CHAINS_OF_MEPHISTOPHELES, MOLDERVINE_CLOAK])
    .battlefield(P0, &[ISLAND, ISLAND, ISLAND, CHAINS_OF_MEPHISTOPHELES])
    .hand(P0, &[DIVINATION, PLAINS])
    .graveyard(P0, &[MOLDERVINE_CLOAK])
    .library(P0, &[ISLAND; 8])
    .actions(&[
        ME.casts(DIVINATION),
        Resolve,
        ME.picks_up_to(MOLDERVINE_CLOAK),
        ME.picks(MOLDERVINE_CLOAK),
        ME.picks_up_to(MOLDERVINE_CLOAK),
        ME.has(Zone::Hand, PLAINS, 1),
        ME.has(Zone::Hand, MOLDERVINE_CLOAK, 1),
        ME.has(Zone::Graveyard, ISLAND, 4),
    ]);

const LAPSE: Scenario = Scenario::new("Memory Lapse puts Ponder on top before Jace can exile it")
    .interaction(&[JACE_VRYNS_PRODIGY, PONDER])
    .permanents(
        P0,
        &[
            Permanent::new(JACE_VRYNS_PRODIGY).transformed(),
            Permanent::new(ISLAND),
        ],
    )
    .graveyard(P0, &[PONDER])
    .hand(P1, &[MEMORY_LAPSE])
    .battlefield(P1, &[ISLAND; 2])
    .actions(&[
        ME.activates("Jace, Telepath Unbound", 1),
        Resolve,
        ME.casts(PONDER),
        THEM.casts(MEMORY_LAPSE),
        ME.library_top(&[PONDER]),
    ]);

const SPHERE: Scenario =
    Scenario::new("Damping Sphere reduces Memorial to War's doubled red mana to one colorless")
        .interaction(&[MANA_REFLECTION, DAMPING_SPHERE])
        .battlefield(P0, &[MEMORIAL_TO_WAR, MANA_REFLECTION])
        .battlefield(P1, &[DAMPING_SPHERE])
        .actions(&[
            ME.activates(MEMORIAL_TO_WAR, 1),
            ME.mana(ManaColor::Colorless, 1),
            ME.mana(ManaColor::Red, 0),
        ]);

const REGENERATION: Scenario = Scenario::new(
    "Austere Command destroys Metallurgeon after its first mode uses up regeneration",
)
.interaction(&[METALLURGEON])
.hand(P0, &[AUSTERE_COMMAND])
.battlefield(P0, &[PLAINS; 6])
.battlefield(P1, &[METALLURGEON, PLAINS])
.actions(&[
    ME.casts(AUSTERE_COMMAND),
    ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
    ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
    THEM.activates(METALLURGEON, 0),
    advance_to(1, TurnStep::BeginningOfCombat),
    THEM.has(Zone::Graveyard, METALLURGEON, 1),
]);

const CONNIVE: Scenario =
    Scenario::new("A phased-out Ledger Shredder keeps only the counter from Slip Out the Back")
        .interaction(&[LEDGER_SHREDDER, LIGHTNING_BOLT])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, props::VANILLA.card])
        .battlefield(P0, &[LEDGER_SHREDDER, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[SLIP_OUT_THE_BACK])
        .battlefield(P1, &[ISLAND])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(LIGHTNING_BOLT),
            ME.targets_player(THEM),
            THEM.casts(SLIP_OUT_THE_BACK),
            ME.picks(props::VANILLA.card),
            advance_to(3, TurnStep::Upkeep),
            ME.has(Zone::Graveyard, props::VANILLA.card, 1),
            ME.has(Zone::Hand, ISLAND, 1),
            THEM.life(14),
            ME.counters(LEDGER_SHREDDER, CounterKind::PlusOne, 1),
        ]);

const CHAPTERS: Scenario = Scenario::new(
    "Urza's Saga keeps its Construct ability and stops gaining lore under Magus of the Moon",
)
.interaction(&[URZAS_SAGA])
.hand(P0, &[URZAS_SAGA])
.battlefield(P0, &[MOUNTAIN; 2])
.hand(P1, &[MAGUS_OF_THE_MOON])
.battlefield(P1, &[MOUNTAIN; 3])
.library(P0, &[ISLAND; 4])
.library(P1, &[ISLAND; 4])
.actions(&[
    ME.plays(URZAS_SAGA),
    Resolve,
    advance_to(3, TurnStep::PrecombatMain),
    Resolve,
    ME.counters(URZAS_SAGA, CounterKind::Lore, 2),
    advance_to(4, TurnStep::PrecombatMain),
    THEM.casts(MAGUS_OF_THE_MOON),
    Resolve,
    advance_to(5, TurnStep::PrecombatMain),
    ME.has_subtype(URZAS_SAGA, Subtype::Mountain, true),
    ME.counters(URZAS_SAGA, CounterKind::Lore, 2),
    Action::activate_granted(P0, URZAS_SAGA, 1),
    Resolve,
    ME.controls("Construct Token", 1),
]);

const LAYERS: Scenario = Scenario::new("Painter's Servant colors itself blue through Dress Down")
    .interaction(&[DRESS_DOWN])
    .battlefield(P0, &[ISLAND; 4])
    .hand(P0, &[PAINTERS_SERVANT, DRESS_DOWN])
    .actions(&[
        ME.casts(PAINTERS_SERVANT),
        Resolve,
        ME.chooses_color(Colors::BLUE),
        ME.casts(DRESS_DOWN),
        Resolve,
        ME.colored(Zone::Battlefield, PAINTERS_SERVANT, Colors::BLUE),
        ME.colored(Zone::Battlefield, DRESS_DOWN, Colors::BLUE),
        ME.colored(Zone::Battlefield, ISLAND, Colors::BLUE),
    ]);

const LIFELINK: Scenario =
    Scenario::new("Slimefoot's death trigger deals damage with lifelink from Deafening Clarion")
        .interaction(&[SLIMEFOOT_THE_STOWAWAY])
        .hand(P0, &[DEAFENING_CLARION])
        .battlefield(
            P0,
            &[MOUNTAIN, PLAINS, PLAINS, PLAINS, SLIMEFOOT_THE_STOWAWAY],
        )
        .library(P0, &[PLAINS; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.activates(SLIMEFOOT_THE_STOWAWAY, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(DEAFENING_CLARION),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            ME.has(Zone::Graveyard, SLIMEFOOT_THE_STOWAWAY, 1),
            Resolve,
            ME.life(22),
            THEM.life(19),
        ]);
