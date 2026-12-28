//! Numbers read of the spells a player cast: the X of the spell an ability triggered on
//! (`vellum_card`'s `Amount::TriggeringX`), the greatest mana value among those cast this turn
//! (`Tally::GreatestCastManaValue`), and the colors among them and the player's permanents
//! (`Amount::PermanentAndSpellColorsThisTurn`).

use vellum_card::{CounterKind, TurnStep, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::library::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

pub(super) const NEV: &str = names::NEV_THE_PRACTICAL_DEAN;
pub(super) const INFINISCOPE: &str = names::BRASS_INFINISCOPE;
pub(super) const ROOTHA: &str = names::ROOTHA_MASTERING_THE_MOMENT;
pub(super) const FAMILY: &str = names::FIRST_FAMILY;
/// {X}{R}: "deals X damage to any target".
const BLAZE: &str = names::BLAZE;
/// {X}{X}, a creature that enters with X +1/+1 counters.
const WALKER: &str = names::HANGARBACK_WALKER;
/// {X}, a creature that enters with X +1/+1 counters.
const ONE: &str = names::ENDLESS_ONE;
const FLOURISHING: &str = names::UNBOUND_FLOURISHING;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const DISENCHANT: &str = names::DISENCHANT;
const BOLT: &str = names::LIGHTNING_BOLT;
const PACT: &str = names::SUMMONERS_PACT;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const ELEMENTAL: &str = "Elemental Token";

pub(super) const NEVS: &[Scenario] = &[
    Scenario::new("Nev gets the X of the first spell with {X} each turn and no later one")
        .interaction(&[BLAZE])
        .battlefield(P0, &[NEV, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BLAZE, BLAZE])
        .actions(&[
            ME.casts(BLAZE),
            ME.x(2),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.counters(NEV, CounterKind::PlusOne, 2),
            Resolve,
            THEM.life(18),
            ME.casts(BLAZE),
            ME.x(1),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            ME.counters(NEV, CounterKind::PlusOne, 2),
        ]),
    // By a ruling, a first such spell cast before Nev entered is still the first.
    Scenario::new("A spell with {X} cast before Nev entered was the first of the turn")
        .interaction(&[BLAZE])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[NEV, BLAZE, BLAZE])
        .actions(&[
            ME.casts(BLAZE),
            ME.x(1),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(NEV),
            Resolve,
            ME.casts(BLAZE),
            ME.x(1),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            ME.counters(NEV, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Nev reads the X of a spell that was countered first")
        .interaction(&[BLAZE])
        .battlefield(P0, &[NEV, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BLAZE])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BLAZE),
            ME.x(2),
            ME.targets_player(THEM),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.has(Zone::Graveyard, BLAZE, 1),
            ME.counters(NEV, CounterKind::PlusOne, 2),
            THEM.life(20),
        ]),
    Scenario::new("Nev counts X once for a spell with {X}{X}")
        .interaction(&[WALKER])
        .battlefield(P0, &[NEV, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[WALKER])
        .actions(&[
            ME.casts(WALKER),
            ME.x(2),
            Resolve,
            ME.counters(NEV, CounterKind::PlusOne, 2),
            Resolve,
            ME.counters(WALKER, CounterKind::PlusOne, 2),
        ]),
    Scenario::new("Nev gets the X that Unbound Flourishing doubled first")
        .interaction(&[ONE, FLOURISHING])
        .battlefield(P0, &[NEV, FLOURISHING, FOREST, FOREST])
        .hand(P0, &[ONE])
        .actions(&[
            ME.casts(ONE),
            ME.x(2),
            // The first ability chosen goes on the stack first and resolves last.
            ME.answers(
                DecisionKind::TriggerOrder,
                Pick::Trigger {
                    card: NEV,
                    ability: 1,
                },
            ),
            Resolve,
            Resolve,
            ME.counters(NEV, CounterKind::PlusOne, 4),
        ]),
    THREE_SEATS,
];

pub(super) const INFINISCOPES: &[Scenario] = &[
    Scenario::new("Brass Infiniscope's delayed ability resolves before the spell and halves X")
        .interaction(&[BLAZE])
        .battlefield(P0, &[INFINISCOPE, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BLAZE])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(INFINISCOPE, 0),
            ME.casts(BLAZE),
            ME.x(3),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.life(21),
            ME.has_cards(Zone::Hand, 1),
            THEM.life(20),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("Two Brass Infiniscopes each draw and gain for the same countered spell")
        .interaction(&[BLAZE])
        .battlefield(P0, &[INFINISCOPE, INFINISCOPE, MOUNTAIN])
        .hand(P0, &[BLAZE])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.activates(INFINISCOPE, 0),
            ME.activates(INFINISCOPE, 0),
            ME.casts(BLAZE),
            ME.x(4),
            ME.targets_player(THEM),
            stack(3),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.has(Zone::Graveyard, BLAZE, 1),
            Resolve,
            ME.life(24),
            ME.has_cards(Zone::Hand, 2),
            THEM.life(20),
        ]),
    // The ability is made while the cost is paid, before the spell becomes cast.
    Scenario::new("Brass Infiniscope tapped to pay for a spell with {X} triggers on that spell")
        .interaction(&[ONE])
        .battlefield(P0, &[INFINISCOPE])
        .hand(P0, &[ONE])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(ONE),
            ME.x(2),
            ME.tapped(INFINISCOPE, 1),
            stack(2),
            Resolve,
            ME.life(21),
            ME.has_cards(Zone::Hand, 1),
            Resolve,
            ME.counters(ONE, CounterKind::PlusOne, 2),
        ]),
    // The mana empties unspent as the phase ends, and the ability still waits for the next spell.
    Scenario::new("Brass Infiniscope's delayed ability outlasts it and an X of 0 gains nothing")
        .interaction(&[ONE, DISENCHANT])
        .battlefield(P0, &[INFINISCOPE, PLAINS])
        .hand(P0, &[ONE, DISENCHANT])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(INFINISCOPE, 0),
            ME.casts(DISENCHANT),
            Resolve,
            ME.controls(INFINISCOPE, 0),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(ONE),
            Resolve,
            ME.life(20),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

pub(super) const ROOTHAS: &[Scenario] = &[
    Scenario::new("Rootha's Elemental has the greatest mana value, a countered X spell's here")
        .interaction(&[BLAZE, BOLT])
        .battlefield(
            P0,
            &[ROOTHA, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[BLAZE, BOLT])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BLAZE),
            ME.x(3),
            ME.targets_player(THEM),
            ME.passes(),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.has(Zone::Graveyard, BLAZE, 1),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.token_pt(ELEMENTAL, 4, 4),
        ]),
    Scenario::new("Rootha makes nothing for a creature spell")
        .battlefield(P0, &[ROOTHA, FOREST, FOREST])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(0),
            ME.controls(ELEMENTAL, 0),
        ]),
    Scenario::new("Rootha triggers for a spell of mana value 0 and its 0/0 Elemental dies")
        .interaction(&[PACT])
        .battlefield(P0, &[ROOTHA])
        .hand(P0, &[PACT])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(PACT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            ME.controls(ELEMENTAL, 0),
        ]),
    Scenario::new("Rootha ignores the greater spell that an opponent cast")
        .interaction(&[BOLT])
        .battlefield(P0, &[ROOTHA, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            THEM.casts(COUNTERSPELL),
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.token_pt(ELEMENTAL, 1, 1),
        ]),
];

pub(super) const FAMILIES: &[Scenario] = &[
    // First Family was cast this turn too, so an empty board still has its green and blue.
    Scenario::new("First Family counts its own two colors with no other")
        .battlefield(P0, &[FOREST, FOREST, ISLAND, ISLAND])
        .hand(P0, &[FAMILY])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(FAMILY),
            Resolve,
            ME.life(22),
            ME.has_cards(Zone::Hand, 2),
        ]),
    // Red is the color of a permanent and of a countered spell, white of a permanent alone, and
    // green and blue of First Family. The opponent's black permanent adds nothing.
    Scenario::new("First Family counts a color of permanents and spells once")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[
                GIANT,
                names::SAVANNAH_LIONS,
                MOUNTAIN,
                FOREST,
                FOREST,
                ISLAND,
                ISLAND,
            ],
        )
        .hand(P0, &[BOLT, FAMILY])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[names::SCATHE_ZOMBIES, ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.passes(),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.casts(FAMILY),
            Resolve,
            ME.life(24),
            ME.has_cards(Zone::Hand, 4),
        ]),
];

/// The third seat of a game of three.
const THIRD: Player = Player(P2);

/// Each seat has a Nev, and the first player casts a spell with {X}.
const THREE_SEATS: Scenario = POD
    .titled("Only the caster's Nev reads the X of their spell")
    .interaction(&[ADELINE, URZA, REKI, BLAZE])
    .battlefield(P0, &[NEV, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .hand(P0, &[BLAZE])
    .battlefield(P1, &[NEV])
    .battlefield(P2, &[NEV])
    .actions(&[
        ME.casts(BLAZE),
        ME.x(2),
        ME.targets_player(THIRD),
        stack(2),
        Resolve,
        ME.counters(NEV, CounterKind::PlusOne, 2),
        THEM.counters(NEV, CounterKind::PlusOne, 0),
        THIRD.counters(NEV, CounterKind::PlusOne, 0),
        Resolve,
        THIRD.life(38),
        THEM.life(40),
    ]);
