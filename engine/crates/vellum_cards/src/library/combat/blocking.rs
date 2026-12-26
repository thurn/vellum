//! Blocking permission, requirements and the record of earlier blocks (CR 509.1).

use super::{
    DecisionKind, GROUND, ME, P0, P1, Pick, Resolve, Scenario, THEM, TurnStep, Zone, advance_to,
    names,
};

const GIVE: &str = names::GIVE_NO_GROUND;
const CLEAVER: &str = names::SLAYERS_CLEAVER;
const RIDE: &str = names::RIDE_DOWN;
const PLAINS: &str = names::PLAINS;
const BEAR: &str = names::GRIZZLY_BEARS;
const LIONS: &str = names::SAVANNAH_LIONS;
const DRONE: &str = names::CULLING_DRONE;
const CRAWLER: &str = names::SLUDGE_CRAWLER;
const BLOCK: DecisionKind = DecisionKind::Blocker;
const TARGET: DecisionKind = DecisionKind::BlockTarget;

pub(super) const EXTRA: &[Scenario] = &[
    Scenario::new("a spell lets an opponent's creature block both attackers")
        .hand(P0, &[GIVE])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, GROUND, LIONS])
        .battlefield(P1, &[BEAR])
        .actions(&[
            ME.casts(GIVE),
            ME.targets(BEAR),
            Resolve,
            THEM.pt(BEAR, 4, 8),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.attacks_with(LIONS),
            THEM.chooses(BLOCK, BEAR),
            THEM.chooses(TARGET, GROUND),
            THEM.chooses(BLOCK, BEAR),
            advance_to(1, TurnStep::DeclareBlockers),
            ME.attacking(GROUND, 1),
            ME.attacking(LIONS, 1),
        ]),
    Scenario::new("returning from exile ends the permission to block twice")
        .interaction(&[names::CLOUDSHIFT])
        .hand(P0, &[GIVE])
        .hand(P1, &[names::CLOUDSHIFT])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, GROUND, LIONS])
        .battlefield(P1, &[BEAR, PLAINS])
        .actions(&[
            ME.casts(GIVE),
            ME.targets(BEAR),
            Resolve,
            ME.passes(),
            THEM.casts(names::CLOUDSHIFT),
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.pt(BEAR, 2, 2),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.attacks_with(LIONS),
            THEM.chooses(BLOCK, BEAR),
            THEM.chooses(TARGET, GROUND),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
        ]),
    Scenario::new("permission to block twice expires before the next turn")
        .hand(P0, &[GIVE])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, BEAR])
        .battlefield(P1, &[GROUND, LIONS])
        .library(P1, &[PLAINS])
        .actions(&[
            ME.casts(GIVE),
            ME.targets(BEAR),
            Resolve,
            ME.pt(BEAR, 4, 8),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            ME.pt(BEAR, 2, 2),
            THEM.passes(),
            THEM.attacks_with(GROUND),
            THEM.attacks_with(LIONS),
            ME.chooses(BLOCK, BEAR),
            ME.chooses(TARGET, GROUND),
            advance_to(2, TurnStep::EndOfCombat),
            ME.life(18),
        ]),
];

pub(super) const REQUIRED: &[Scenario] = &[
    Scenario::new("either Eldrazi suffices and other creatures may also block")
        .interaction(&[DRONE, CRAWLER])
        .battlefield(P0, &[CLEAVER, GROUND, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[DRONE, CRAWLER, BEAR])
        .actions(&[
            ME.activates(CLEAVER, 2),
            Resolve,
            ME.pt(GROUND, 5, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            THEM.deciding(BLOCK, 3),
            THEM.chooses(BLOCK, BEAR),
            THEM.deciding(BLOCK, 2),
            THEM.chooses(BLOCK, DRONE),
            THEM.deciding(BLOCK, 2),
            THEM.answers(BLOCK, Pick::Done),
            advance_to(1, TurnStep::DeclareBlockers),
            THEM.controls(CRAWLER, 1),
        ]),
    Scenario::new("menace requires a second blocker beside the Eldrazi")
        .interaction(&[DRONE, names::ALLEY_STRANGLER])
        .battlefield(
            P0,
            &[
                CLEAVER,
                names::ALLEY_STRANGLER,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .battlefield(P1, &[DRONE, BEAR, LIONS])
        .actions(&[
            ME.activates(CLEAVER, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::ALLEY_STRANGLER),
            THEM.deciding(BLOCK, 3),
            THEM.chooses(BLOCK, DRONE),
            THEM.deciding(BLOCK, 2),
            THEM.chooses(BLOCK, BEAR),
            THEM.deciding(BLOCK, 2),
            THEM.answers(BLOCK, Pick::Done),
        ]),
    Scenario::new("an Eldrazi without flying cannot be required to block a flier")
        .interaction(&[DRONE])
        .battlefield(
            P0,
            &[CLEAVER, names::WIND_DRAKE, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .battlefield(P1, &[DRONE, names::SERRA_ANGEL])
        .actions(&[
            ME.activates(CLEAVER, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::WIND_DRAKE),
            THEM.deciding(BLOCK, 2),
            THEM.answers(BLOCK, Pick::Done),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(15),
        ]),
    Scenario::new("the defender need not pay for a required block")
        .interaction(&[DRONE, names::ARCHANGEL_OF_TITHES])
        .battlefield(
            P0,
            &[
                CLEAVER,
                GROUND,
                names::ARCHANGEL_OF_TITHES,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .battlefield(P1, &[DRONE, PLAINS])
        .actions(&[
            ME.activates(CLEAVER, 2),
            ME.targets(GROUND),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.attacks_with(names::ARCHANGEL_OF_TITHES),
            THEM.answers(BLOCK, Pick::Done),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.tapped(PLAINS, 0),
            THEM.life(12),
        ]),
    Scenario::new("an Eldrazi may obey either of two competing requirements")
        .interaction(&[DRONE, names::LURE])
        .hand(P0, &[names::LURE])
        .battlefield(
            P0,
            &[
                CLEAVER,
                GROUND,
                BEAR,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .battlefield(P1, &[DRONE])
        .actions(&[
            ME.casts(names::LURE),
            ME.targets(BEAR),
            Resolve,
            ME.activates(CLEAVER, 2),
            ME.targets(GROUND),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.attacks_with(BEAR),
            THEM.deciding(TARGET, 2),
            THEM.chooses(TARGET, BEAR),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(15),
        ]),
];

pub(super) const EARLIER: &[Scenario] = &[
    Scenario::new("both attackers trample after their shared blocker is destroyed")
        .interaction(&[names::PALACE_GUARD])
        .hand(P0, &[RIDE])
        .battlefield(P0, &[PLAINS, names::MOUNTAIN, GROUND, LIONS])
        .battlefield(P1, &[names::PALACE_GUARD])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.attacks_with(LIONS),
            THEM.chooses(BLOCK, names::PALACE_GUARD),
            THEM.chooses(TARGET, GROUND),
            THEM.chooses(BLOCK, names::PALACE_GUARD),
            advance_to(1, TurnStep::DeclareBlockers),
            ME.casts(RIDE),
            Resolve,
            THEM.has(Zone::Graveyard, names::PALACE_GUARD, 1),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(16),
        ]),
    Scenario::new("the attacker tramples even when its blocker survives destruction")
        .interaction(&[names::DARKSTEEL_MYR])
        .hand(P0, &[RIDE])
        .battlefield(P0, &[PLAINS, names::MOUNTAIN, GROUND])
        .battlefield(P1, &[names::DARKSTEEL_MYR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            THEM.chooses(BLOCK, names::DARKSTEEL_MYR),
            advance_to(1, TurnStep::DeclareBlockers),
            ME.casts(RIDE),
            Resolve,
            advance_to(1, TurnStep::EndOfCombat),
            THEM.controls(names::DARKSTEEL_MYR, 1),
            THEM.life(19),
        ]),
];
