//! Triggered abilities ([CR 603](https://yawgatog.com/resources/magic-rules/#R603)).

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const SKYDIVER: &str = names::THIEVING_SKYDIVER;
const SMALL_ARTIFACT: &str = props::EQUIPMENT.card;
const LARGE_ARTIFACT: &str = names::TRINISPHERE;
const KICK_SKYDIVER: Action = Action::Cast {
    player: P0,
    card: SKYDIVER,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// The enters ability uses the X of its spell. At X=1 the Scimitar is the only
/// target, and at X=3 the controller may choose the Trinisphere instead.
pub const X_FROM_SPELL: &[Scenario] = &[
    Scenario::new("An enters trigger with X excludes the larger artifact at X=1")
        .interaction(&[LARGE_ARTIFACT])
        .battlefield(P0, &[names::ISLAND; 5])
        .battlefield(P1, &[SMALL_ARTIFACT, LARGE_ARTIFACT])
        .hand(P0, &[SKYDIVER])
        .actions(&[
            KICK_SKYDIVER,
            ME.x(1),
            Resolve,
            Resolve,
            ME.controls(SMALL_ARTIFACT, 1),
            THEM.controls(LARGE_ARTIFACT, 1),
        ]),
    Scenario::new("An enters trigger with X can target the larger artifact at X=3")
        .interaction(&[LARGE_ARTIFACT])
        .battlefield(P0, &[names::ISLAND; 5])
        .battlefield(P1, &[SMALL_ARTIFACT, LARGE_ARTIFACT])
        .hand(P0, &[SKYDIVER])
        .actions(&[
            KICK_SKYDIVER,
            ME.x(3),
            Resolve,
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(LARGE_ARTIFACT),
            Resolve,
            ME.controls(LARGE_ARTIFACT, 1),
            THEM.controls(SMALL_ARTIFACT, 1),
        ]),
];

/// The step trigger can fire during an opponent's turn as well as its controller's.
pub const OPPONENTS_STEP: &[Scenario] =
    &[
        Scenario::new("Dress Down is sacrificed at the start of the opposing end step")
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[names::DRESS_DOWN])
            .actions(&[
                advance_to(2, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(names::DRESS_DOWN, 0),
                ME.has(Zone::Graveyard, names::DRESS_DOWN, 1),
            ]),
    ];

/// "At the beginning of each player's upkeep, this artifact deals 1 damage to that player":
/// "that player" is the player whose upkeep it is, the controller in their own upkeep and the
/// opponent in theirs.
pub const EACH_UPKEEP: &[Scenario] =
    &[
        Scenario::new("Copper Tablet deals 1 damage to each player in their own upkeep")
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[names::COPPER_TABLET])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                stack(1),
                Resolve,
                THEM.life(19),
                ME.life(20),
                advance_to(3, TurnStep::Upkeep),
                stack(1),
                Resolve,
                ME.life(19),
                THEM.life(19),
            ]),
    ];

const OVERLORD: &str = names::OVERLORD_OF_THE_MISTMOORS;

/// “Your end step” names the ability controller's turn. The opposing end step
/// passes without removing the counter.
pub const CONTROLLERS_END_STEP: &[Scenario] =
    &[Scenario::new("Your end step excludes the opposing turn")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[names::PLAINS; 4])
        .hand(P0, &[OVERLORD])
        .actions(&[
            Action::Cast {
                player: P0,
                card: OVERLORD,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            Resolve,
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.counters(OVERLORD, CounterKind::Time, 3),
            advance_to(2, TurnStep::End),
            stack(0),
            ME.counters(OVERLORD, CounterKind::Time, 3),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            stack(1),
            Resolve,
            ME.counters(OVERLORD, CounterKind::Time, 2),
        ])];

const HARMONIC: &str = names::HARMONIC_SLIVER;
const SLIVER: &str = names::MUSCLE_SLIVER;

/// "All Slivers have 'When this permanent enters, destroy target artifact or enchantment.'": a
/// triggered ability that a static ability grants. Each Sliver that enters has it as it enters,
/// Harmonic Sliver among them (CR 603.6a), and each Harmonic Sliver grants one instance of it
/// (CR 113.2c). Its controller is the controller of the Sliver that entered.
pub const GRANTED_ENTERS: &[Scenario] = &[
    Scenario::new("A granted enters trigger fires for the granting Sliver itself")
        .battlefield(P0, &[names::FOREST, names::FOREST, names::PLAINS])
        .hand(P0, &[HARMONIC])
        .battlefield(P1, &[SMALL_ARTIFACT])
        .actions(&[
            ME.casts(HARMONIC),
            Resolve,
            stack(1),
            Resolve,
            THEM.controls(SMALL_ARTIFACT, 0),
            THEM.has(Zone::Graveyard, SMALL_ARTIFACT, 1),
        ]),
    Scenario::new("A granted enters trigger fires for a Sliver that enters later")
        .interaction(&[SLIVER])
        .battlefield(P0, &[HARMONIC, names::FOREST, names::FOREST])
        .hand(P0, &[SLIVER])
        .battlefield(P1, &[SMALL_ARTIFACT])
        .actions(&[
            ME.casts(SLIVER),
            Resolve,
            stack(1),
            Resolve,
            THEM.controls(SMALL_ARTIFACT, 0),
        ]),
    Scenario::new("Two granting Slivers make a third Sliver's enters trigger fire twice")
        .interaction(&[SLIVER])
        .battlefield(P0, &[HARMONIC, HARMONIC, names::FOREST, names::FOREST])
        .hand(P0, &[SLIVER])
        .battlefield(P1, &[SMALL_ARTIFACT, names::ORNITHOPTER])
        .actions(&[
            ME.casts(SLIVER),
            Resolve,
            ME.targets(SMALL_ARTIFACT),
            ME.targets(names::ORNITHOPTER),
            stack(2),
            Resolve,
            Resolve,
            THEM.controls(SMALL_ARTIFACT, 0),
            THEM.controls(names::ORNITHOPTER, 0),
        ]),
    Scenario::new("A non-Sliver entering has no granted enters trigger")
        .battlefield(P0, &[HARMONIC, names::ISLAND, names::ISLAND])
        .hand(P0, &[props::VANILLA.card])
        .battlefield(P1, &[SMALL_ARTIFACT])
        .actions(&[
            ME.casts(props::VANILLA.card),
            Resolve,
            stack(0),
            THEM.controls(SMALL_ARTIFACT, 1),
        ]),
    Scenario::new("An opponent's Sliver entering triggers for the opponent")
        .interaction(&[SLIVER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[HARMONIC, SMALL_ARTIFACT])
        .battlefield(P1, &[names::FOREST, names::FOREST, names::ORNITHOPTER])
        .hand(P1, &[SLIVER])
        .actions(&[
            THEM.casts(SLIVER),
            Resolve,
            THEM.targets(SMALL_ARTIFACT),
            Resolve,
            ME.controls(SMALL_ARTIFACT, 0),
            THEM.controls(names::ORNITHOPTER, 1),
        ]),
];

const CAULDRON: &str = names::AGATHAS_SOUL_CAULDRON;

/// A reflexive trigger (`Effect::Reflexive`, CR 603.12) fires during resolution when its
/// condition holds, putting a separate ability on the stack whose target is chosen then.
pub const REFLEXIVE: &[Scenario] = &[
    Scenario::new(
        "A creature card exiled fires the reflexive trigger and puts a counter on the target",
    )
    .battlefield(P0, &[CAULDRON, props::VANILLA.card, props::FLIER.card])
    .graveyard(P1, &[props::GREEN_CREATURE.card])
    .actions(&[
        ME.activates(CAULDRON, 2),
        Resolve,
        stack(1),
        ME.deciding(DecisionKind::Target, 2),
        ME.targets(props::FLIER.card),
        Resolve,
        THEM.has(Zone::Exile, props::GREEN_CREATURE.card, 1),
        ME.counters(props::FLIER.card, CounterKind::PlusOne, 1),
        ME.counters(props::VANILLA.card, CounterKind::PlusOne, 0),
    ]),
    Scenario::new("A noncreature card exiled does not fire the reflexive trigger")
        .battlefield(P0, &[CAULDRON, props::VANILLA.card])
        .graveyard(P1, &[names::ISLAND])
        .actions(&[
            ME.activates(CAULDRON, 2),
            Resolve,
            stack(0),
            THEM.has(Zone::Exile, names::ISLAND, 1),
            ME.counters(props::VANILLA.card, CounterKind::PlusOne, 0),
        ]),
];

const CRYOMANCER: &str = names::SEASONED_CRYOMANCER;

/// A reflexive trigger that carries a count (`Effect::Reflexive`'s `carrying`, CR 603.12):
/// Seasoned Cryomancer discards a land and a nonland card, so "up to that many target
/// creatures" is up to one, and the creature chosen is tapped with a stun counter.
pub const REFLEXIVE_COUNT: &[Scenario] = &[Scenario::new(
    "A reflexive trigger carrying one nonland discard taps and stuns up to one creature",
)
.hand(P0, &[CRYOMANCER, names::PLAINS])
.battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
.battlefield(P1, &[props::VANILLA.card])
.library(P0, &[names::ISLAND, props::ARTIFACT.card, names::ISLAND])
.actions(&[
    ME.casts(CRYOMANCER),
    Resolve,
    Resolve,
    ME.picks(names::ISLAND),
    ME.picks(props::ARTIFACT.card),
    ME.target_count(1),
    ME.targets(props::VANILLA.card),
    Resolve,
    THEM.tapped(props::VANILLA.card, 1),
    THEM.counters(props::VANILLA.card, CounterKind::Stun, 1),
])];

const SIDISI: &str = names::SIDISI_BROOD_TYRANT;
const ZOMBIE: &str = "Zombie Token";

/// Three creature cards in one mill give Sidisi one trigger and one Zombie.
pub const ONE_OR_MORE_MILLED: &[Scenario] = &[
    Scenario::new("Sidisi creates one Zombie for three creatures milled together")
        .battlefield(
            P0,
            &[names::ISLAND, names::SWAMP, names::FOREST, names::FOREST],
        )
        .hand(P0, &[SIDISI])
        .library(P0, &[props::VANILLA.card; 3])
        .actions(&[
            ME.casts(SIDISI),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, props::VANILLA.card, 3),
            stack(1),
            Resolve,
            ME.controls(ZOMBIE, 1),
        ]),
    Scenario::new("Sidisi ignores noncreature cards milled together")
        .battlefield(
            P0,
            &[names::ISLAND, names::SWAMP, names::FOREST, names::FOREST],
        )
        .hand(P0, &[SIDISI])
        .library(P0, &[props::INSTANT.card; 3])
        .actions(&[
            ME.casts(SIDISI),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, props::INSTANT.card, 3),
            stack(0),
            ME.controls(ZOMBIE, 0),
        ]),
    Scenario::new("Sidisi triggers for a creature found below the top of the library")
        .interaction(&[names::ENTOMB])
        .battlefield(P0, &[SIDISI, names::SWAMP])
        .hand(P0, &[names::ENTOMB])
        .library(P0, &[names::ISLAND, props::VANILLA.card])
        .actions(&[
            ME.casts(names::ENTOMB),
            Resolve,
            ME.picks(props::VANILLA.card),
            stack(1),
            Resolve,
            ME.controls(ZOMBIE, 1),
        ]),
    Scenario::new("Sidisi ignores a creature put into the graveyard from the battlefield")
        .interaction(&[names::GET_LOST])
        .battlefield(
            P0,
            &[SIDISI, props::VANILLA.card, names::PLAINS, names::PLAINS],
        )
        .hand(P0, &[names::GET_LOST])
        .actions(&[
            ME.casts(names::GET_LOST),
            ME.targets(props::VANILLA.card),
            Resolve,
            ME.has(Zone::Graveyard, props::VANILLA.card, 1),
            stack(0),
        ]),
];

/// Attacking taps the attacker (see [CR 508.1f]): "The active player taps the chosen
/// creatures." So "whenever this creature becomes tapped" triggers as Fallowsage attacks.
///
/// [CR 508.1f]: https://yawgatog.com/resources/magic-rules/#R5081f
pub const BECOMES_TAPPED: &[Scenario] =
    &[
        Scenario::new("Fallowsage attacks and its controller draws a card")
            .battlefield(P0, &[names::FALLOWSAGE])
            .library(P0, &[names::ISLAND, names::ISLAND])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(names::FALLOWSAGE),
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, names::ISLAND, 1),
                ME.tapped(names::FALLOWSAGE, 1),
            ]),
    ];

/// A sacrifice made to pay a cost is made by the player who activates the ability (see
/// [CR 701.21a]): "To sacrifice a permanent, its controller moves it from the battlefield
/// directly to its owner's graveyard." Fleshtaker's own ability sacrifices another creature,
/// so its "whenever you sacrifice another creature" ability triggers, and resolves before the
/// activated ability, which is below it on the stack.
///
/// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
pub const SACRIFICES: &[Scenario] = &[Scenario::new(
    "Fleshtaker's own ability sacrifices another creature and its controller gains 1 life and scries 1",
)
.battlefield(P0, &[names::FLESHTAKER, props::VANILLA.card, names::SWAMP])
.library(P0, &[names::ISLAND, names::PLAINS])
.actions(&[
    ME.activates(names::FLESHTAKER, 1),
    ME.has(Zone::Graveyard, props::VANILLA.card, 1),
    Resolve,
    ME.done_picking(),
    ME.life(21),
    ME.library_top(&[names::ISLAND]),
    Resolve,
    ME.pt(names::FLESHTAKER, 4, 4),
    ME.passes(),
    ME.done_attacking(),
    advance_to(2, TurnStep::Upkeep),
    ME.pt(names::FLESHTAKER, 2, 2),
])];

/// Speed's inherent ability ([CR 702.179d]): "Whenever one or more opponents lose life during
/// your turn, if your speed is less than 4, your speed increases by 1. This ability triggers
/// only once each turn." Walking Sarcophagus gives its controller speed 1 as it enters. The
/// first Lightning Bolt to the opponent raises it to 2, the second in the same turn does not,
/// and a third in the opponent's turn raises nothing.
///
/// [CR 702.179d]: https://yawgatog.com/resources/magic-rules/#R702179d
pub const SPEED_RISES_ONCE_A_TURN: &[Scenario] =
    &[
        Scenario::new("speed rises once a turn, only in its player's turn")
            .interaction(&[names::LIGHTNING_BOLT])
            .battlefield(P0, &[names::MOUNTAIN; 5])
            .hand(
                P0,
                &[
                    names::WALKING_SARCOPHAGUS,
                    names::LIGHTNING_BOLT,
                    names::LIGHTNING_BOLT,
                    names::LIGHTNING_BOLT,
                ],
            )
            .library(P0, &[names::ISLAND, names::ISLAND])
            .library(P1, &[names::ISLAND, names::ISLAND])
            .actions(&[
                ME.speed(0),
                ME.casts(names::WALKING_SARCOPHAGUS),
                Resolve,
                ME.speed(1),
                ME.casts(names::LIGHTNING_BOLT),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                ME.speed(2),
                ME.casts(names::LIGHTNING_BOLT),
                ME.targets_player(THEM),
                Resolve,
                stack(0),
                ME.speed(2),
                advance_to(2, TurnStep::Upkeep),
                THEM.passes(),
                ME.casts(names::LIGHTNING_BOLT),
                ME.targets_player(THEM),
                stack(0),
                THEM.life(11),
                ME.speed(2),
                THEM.speed(0),
            ]),
    ];

/// "When you cycle this card" triggers as the cycling ability is activated (see [CR 702.29c]):
/// "'When you cycle this card' means 'When you discard this card to pay an activation cost of
/// a cycling ability.'" The trigger goes on the stack above the cycling ability, so Shark
/// Typhoon's Shark, as large as the X paid, is there before the card is drawn.
///
/// [CR 702.29c]: https://yawgatog.com/resources/magic-rules/#R70229c
pub const CYCLED: &[Scenario] =
    &[
        Scenario::new("Shark Typhoon cycled for X = 2 makes a 2/2 flying Shark, then draws")
            .battlefield(P0, &[names::ISLAND; 4])
            .hand(P0, &[names::SHARK_TYPHOON])
            .library(P0, &[names::ISLAND, names::ISLAND])
            .actions(&[
                ME.activates(names::SHARK_TYPHOON, 1),
                ME.x(2),
                Resolve,
                ME.token_pt(crate::tokens::SHARK_TOKEN, 2, 2),
                ME.has_cards(Zone::Hand, 0),
                Resolve,
                ME.has(Zone::Hand, names::ISLAND, 1),
            ]),
    ];

/// Sentinel's enters and attack triggers each make a Map, even in the same turn.
pub const ENTERS_OR_ATTACKS: &[Scenario] =
    &[
        Scenario::new("Sentinel of the Nameless City enters and attacks for two Maps")
            .interaction(&[names::LIGHTNING_GREAVES])
            .battlefield(
                P0,
                &[
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::LIGHTNING_GREAVES,
                ],
            )
            .hand(P0, &[names::SENTINEL_OF_THE_NAMELESS_CITY])
            .actions(&[
                ME.casts(names::SENTINEL_OF_THE_NAMELESS_CITY),
                Resolve,
                Resolve,
                ME.controls(crate::tokens::MAP_TOKEN, 1),
                ME.activates(names::LIGHTNING_GREAVES, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(names::SENTINEL_OF_THE_NAMELESS_CITY),
                Resolve,
                ME.controls(crate::tokens::MAP_TOKEN, 2),
                ME.tapped(names::SENTINEL_OF_THE_NAMELESS_CITY, 0),
            ]),
    ];

const RAIDER: &str = names::ACADEMY_RAIDER;
const WALL: &str = names::ACADEMY_WALL;
const NOTE: &str = names::MENTAL_NOTE;
const REASON: &str = names::ABANDON_REASON;

pub const COMBAT_DISCARD: &[Scenario] = &[Scenario::new(
    "Four damage from Academy Raider triggers one discard and draw before madness",
)
.interaction(&[names::GIANT_GROWTH, REASON])
.hand(P0, &[names::GIANT_GROWTH, REASON])
.battlefield(
    P0,
    &[RAIDER, names::FOREST, names::MOUNTAIN, names::MOUNTAIN],
)
.library(P0, &[names::SWAMP, names::ISLAND])
.actions(&[
    ME.casts(names::GIANT_GROWTH),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(RAIDER),
    advance_to(1, TurnStep::CombatDamage),
    THEM.life(16),
    stack(1),
    Resolve,
    ME.yes(),
    ME.yes(),
    ME.target_count(1),
    ME.has(Zone::Hand, names::SWAMP, 1),
    Resolve,
    ME.pt(RAIDER, 5, 4),
    stack(0),
])];

pub const CAST_AND_LOOT: &[Scenario] = &[
    Scenario::new("Academy Wall draws and discards before Mental Note mills")
        .interaction(&[NOTE])
        .hand(P0, &[NOTE, names::SWAMP])
        .battlefield(P0, &[WALL, names::ISLAND])
        .library(
            P0,
            &[names::FOREST, names::PLAINS, names::ISLAND, names::MOUNTAIN],
        )
        .actions(&[
            ME.casts(NOTE),
            stack(2),
            Resolve,
            ME.yes(),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(names::FOREST),
            ME.has(Zone::Graveyard, names::FOREST, 1),
            ME.has_cards(Zone::Library, 3),
            Resolve,
            ME.has(Zone::Hand, names::MOUNTAIN, 1),
            ME.has(Zone::Hand, names::SWAMP, 1),
        ]),
    Scenario::new("Academy Wall still draws and discards after Mental Note is countered")
        .interaction(&[NOTE])
        .hand(P0, &[NOTE, names::SWAMP])
        .battlefield(P0, &[WALL, names::ISLAND])
        .hand(P1, &[props::INSTANT.card])
        .battlefield(P1, &[names::ISLAND; 2])
        .library(
            P0,
            &[names::FOREST, names::PLAINS, names::ISLAND, names::MOUNTAIN],
        )
        .actions(&[
            ME.casts(NOTE),
            THEM.casts(props::INSTANT.card),
            Resolve,
            ME.has(Zone::Graveyard, NOTE, 1),
            stack(1),
            Resolve,
            ME.yes(),
            ME.picks(names::SWAMP),
            ME.has(Zone::Graveyard, names::SWAMP, 1),
            ME.has(Zone::Hand, names::FOREST, 1),
            ME.has_cards(Zone::Library, 3),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (RAIDER, COMBAT_DISCARD),
    (WALL, CAST_AND_LOOT),
    (names::SENTINEL_OF_THE_NAMELESS_CITY, ENTERS_OR_ATTACKS),
    (names::THIEVING_SKYDIVER, X_FROM_SPELL),
    (names::OVERLORD_OF_THE_MISTMOORS, CONTROLLERS_END_STEP),
    (names::DRESS_DOWN, OPPONENTS_STEP),
    (names::COPPER_TABLET, EACH_UPKEEP),
    (names::FALLOWSAGE, BECOMES_TAPPED),
    (names::SHARK_TYPHOON, CYCLED),
    (names::FLESHTAKER, SACRIFICES),
    (names::HARMONIC_SLIVER, GRANTED_ENTERS),
    (names::SIDISI_BROOD_TYRANT, ONE_OR_MORE_MILLED),
    (names::AGATHAS_SOUL_CAULDRON, REFLEXIVE),
    (names::SEASONED_CRYOMANCER, REFLEXIVE_COUNT),
    (names::WALKING_SARCOPHAGUS, SPEED_RISES_ONCE_A_TURN),
];
