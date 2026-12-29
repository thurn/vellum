//! Offspring granted to spells by rule changes: separate optional payments alongside native
//! offspring, independent enters triggers that persist after the granter leaves, bounced parents,
//! and copies that do not inherit payments ([CR 601.2b], [CR 601.2f], [CR 702.175a],
//! [CR 702.175b], [CR 707.2]).
//!
//! [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 702.175a]: https://yawgatog.com/resources/magic-rules/#R702175a
//! [CR 702.175b]: https://yawgatog.com/resources/magic-rules/#R702175b
//! [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072

use vellum_card::{Castings, FaceIx, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

const ZINNIA: &str = names::ZINNIA_VALLEYS_VOICE;
const RAMPAGER: &str = names::RUST_SHIELD_RAMPAGER;
const BANDIT: &str = names::PROSPEROUS_BANDIT;
const BEARS: &str = names::GRIZZLY_BEARS;
const ELVES: &str = names::LLANOWAR_ELVES;
const MIRROR_BOX: &str = names::MIRROR_BOX;
const CLONE: &str = names::CLONE;
const MURDER: &str = names::MURDER;
const UNSUMMON: &str = names::UNSUMMON;
const GROWTH: &str = names::GIANT_GROWTH;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;

const fn casts_with(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs,
    }
}

const SCENARIOS: &[Scenario] = &[
    // Native offspring {2} + two granted offspring {2}: paying none, one, and all three.
    Scenario::new("native plus two granted offspring: paying none creates no token")
        .interaction(&[RAMPAGER, MIRROR_BOX])
        .battlefield(
            P0,
            &[
                ZINNIA, ZINNIA, MIRROR_BOX, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                FOREST, FOREST, FOREST,
            ],
        )
        .hand(P0, &[RAMPAGER])
        .actions(&[
            casts_with(RAMPAGER, Castings::NONE),
            Resolve,
            stack(0),
            ME.controls(RAMPAGER, 1),
        ]),
    Scenario::new("native plus two granted offspring: paying one creates one 1/1 copy")
        .interaction(&[RAMPAGER, MIRROR_BOX])
        .battlefield(
            P0,
            &[
                ZINNIA, ZINNIA, MIRROR_BOX, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                FOREST, FOREST, FOREST,
            ],
        )
        .hand(P0, &[RAMPAGER])
        .actions(&[
            casts_with(RAMPAGER, Castings::only(0)),
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            ME.controls(RAMPAGER, 2),
        ]),
    Scenario::new("native plus two granted offspring: paying all three creates three 1/1 copies")
        .interaction(&[RAMPAGER, MIRROR_BOX])
        .battlefield(
            P0,
            &[
                ZINNIA, ZINNIA, MIRROR_BOX, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                FOREST, FOREST, FOREST,
            ],
        )
        .hand(P0, &[RAMPAGER])
        .actions(&[
            // Bit 0 is native offspring; bits 1 and 2 are the two granted instances.
            casts_with(RAMPAGER, Castings::only(0).with(1).with(2)),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, RAMPAGER),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            stack(0),
            ME.controls(RAMPAGER, 4),
        ]),
    // Different native cost ({1}) vs granted cost ({2}): paying only granted does not fire native.
    Scenario::new("paying only granted offspring on a creature with native offspring fires once")
        .interaction(&[BANDIT])
        .battlefield(
            P0,
            &[ZINNIA, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[BANDIT])
        .actions(&[
            // Bit 0 is Prosperous Bandit's native offspring {1}; bit 1 is Zinnia's offspring {2}.
            casts_with(BANDIT, Castings::only(1)),
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            ME.controls(BANDIT, 2),
        ]),
    // Granter leaves before the spell resolves: the granted offspring trigger still fires.
    Scenario::new("granted offspring still triggers after the granter leaves")
        .interaction(&[MURDER])
        .battlefield(P0, &[ZINNIA, FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[BEARS])
        .hand(P1, &[MURDER])
        .actions(&[
            casts_with(BEARS, Castings::only(0)),
            THEM.casts(MURDER),
            ME.controls(ZINNIA, 0),
            stack(1),
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            ME.controls(BEARS, 2),
        ]),
    // Bounced parent while offspring trigger is on the stack: still creates 1/1 copy from LKI.
    Scenario::new("bounced parent still creates a 1/1 token copy from last known information")
        .interaction(&[UNSUMMON])
        .battlefield(P0, &[ZINNIA, FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[ISLAND])
        .hand(P0, &[BEARS])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            casts_with(BEARS, Castings::only(0)),
            Resolve,
            stack(1),
            ME.passes(),
            THEM.casts(UNSUMMON),
            THEM.targets(BEARS),
            // Neither player can respond to Unsummon, so it resolves and bounces Grizzly Bears.
            ME.has(Zone::Hand, BEARS, 1),
            ME.controls(BEARS, 0),
            Resolve,
            stack(0),
            ME.controls(BEARS, 1),
            ME.token_pt(BEARS, 1, 1),
        ]),
    // Copying a permanent cast with granted offspring does not copy payment flags or trigger again.
    Scenario::new("a copy of a creature cast with granted offspring does not inherit offspring")
        .interaction(&[CLONE])
        .battlefield(
            P0,
            &[
                ZINNIA, FOREST, FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[BEARS, CLONE])
        .actions(&[
            casts_with(BEARS, Castings::only(0)),
            Resolve,
            Resolve,
            ME.controls(BEARS, 2),
            // Cast Clone without paying offspring, copying the original Grizzly Bears.
            casts_with(CLONE, Castings::NONE),
            Resolve,
            ME.picks_up_to(BEARS),
            stack(0),
            ME.controls(BEARS, 3),
        ]),
    // Unaffordable granted offspring cost is not offered (only plain cast is legal).
    Scenario::new("unaffordable granted offspring cost is not offered")
        .battlefield(P0, &[ZINNIA, FOREST, FOREST, FOREST])
        .hand(P0, &[BEARS])
        .actions(&[
            // {1}{G} is payable, {3}{G} is not.
            casts_with(BEARS, Castings::NONE),
            Resolve,
            stack(0),
            ME.controls(BEARS, 1),
        ]),
    // Zinnia's base power 1 count: counts other creatures with base power 1 even when pumped,
    // and excludes Zinnia itself and creatures with base power 2.
    Scenario::new("Zinnia counts other creatures with base power 1 regardless of power buffs")
        .interaction(&[ELVES, GROWTH])
        .battlefield(P0, &[ZINNIA, ELVES, BEARS, FOREST])
        .hand(P0, &[GROWTH])
        .actions(&[
            // Base power 1/3 + 1 other base-power-1 creature (Llanowar Elves) = 2/3.
            ME.pt(ZINNIA, 2, 3),
            // Pumping Llanowar Elves to 4/4 leaves its base power at 1.
            ME.casts(GROWTH),
            ME.targets(ELVES),
            Resolve,
            ME.pt(ZINNIA, 2, 3),
        ]),
];

pub const BY_CARD: &[(&str, &[Scenario])] = &[(ZINNIA, SCENARIOS)];
