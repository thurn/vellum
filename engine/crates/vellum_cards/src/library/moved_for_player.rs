//! Cards that act once for each player and then ask what was moved for each of them: the power of
//! the creature each opponent exiled, and the card each player exiled
//! ([`vellum_card::Objects::MovedForPlayer`]). The other cards here target once for each player,
//! or target a different player with each mode. Each player's targets are their own permanents
//! (see [CR 601.2c]), and an illegal one leaves the others affected (see [CR 608.2b]).
//!
//! [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
//! [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b

use vellum_card::Zone;
use vellum_engine::DecisionKind;
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Pick, Player, Resolve, THEM};

use crate::{names, props};

const LIGHT: &str = names::OLORINS_SEARING_LIGHT;
const GUFF: &str = names::GUFF_REWRITES_HISTORY;

const LICH: &str = names::VINDICTIVE_LICH;
const BALROG: &str = names::THE_BALROG_OF_MORIA;

const SWAMP: &str = names::SWAMP;
const MURDER: &str = names::MURDER;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const BOLT: &str = names::LIGHTNING_BOLT;
const DIVINATION: &str = names::DIVINATION;
const BEARS: &str = props::GREEN_CREATURE.card;
const GIANT: &str = names::HILL_GIANT;
const ORNITHOPTER: &str = names::ORNITHOPTER;

const fn light(title: &'static str) -> Scenario {
    Scenario::new(title)
        .battlefield(P0, &[PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[LIGHT])
}

const LIGHT_SCENARIOS: &[Scenario] = &[
    light("Olorin's Searing Light damages each opponent by the power of their own creature")
        .seats(3)
        .interaction(&[BOLT, DIVINATION])
        .graveyard(P0, &[BOLT, DIVINATION])
        .battlefield(P1, &[BEARS, GIANT])
        .battlefield(P2, &[BEARS])
        .actions(&[
            ME.casts(LIGHT),
            Resolve,
            THEM.has(Zone::Exile, GIANT, 1),
            THEM.controls(BEARS, 1),
            Player(P2).has(Zone::Exile, BEARS, 1),
            THEM.life(17),
            Player(P2).life(18),
            ME.life(20),
        ]),
    light("Olorin's Searing Light deals no damage without spell mastery")
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.casts(LIGHT),
            Resolve,
            THEM.has(Zone::Exile, GIANT, 1),
            THEM.life(20),
        ]),
    light("Olorin's Searing Light deals nothing to an opponent with no creature")
        .seats(3)
        .interaction(&[BOLT, DIVINATION])
        .graveyard(P0, &[BOLT, DIVINATION])
        .battlefield(P2, &[GIANT])
        .actions(&[
            ME.casts(LIGHT),
            Resolve,
            THEM.life(20),
            Player(P2).life(17),
        ]),
];

const fn guff(title: &'static str) -> Scenario {
    Scenario::new(title)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[GUFF])
}

const GUFF_SCENARIOS: &[Scenario] = &[
    guff("Guff Rewrites History lets each player cast the card they exiled")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, ORNITHOPTER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(GUFF),
            ME.targets(ORNITHOPTER),
            ME.targets(BEARS),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, ORNITHOPTER),
            THEM.chooses(DecisionKind::CastOffer, BEARS),
            Resolve,
            Resolve,
            ME.controls(ORNITHOPTER, 1),
            THEM.controls(BEARS, 1),
        ]),
    guff("Guff Rewrites History leaves a declined card in exile and bottoms the lands")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, ORNITHOPTER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(GUFF),
            ME.targets(ORNITHOPTER),
            ME.targets(BEARS),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            THEM.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.has(Zone::Exile, ORNITHOPTER, 1),
            THEM.has(Zone::Exile, BEARS, 1),
        ]),
    // One invalid target: its player is left alone, and the other's permanent is shuffled.
    guff("Guff Rewrites History still shuffles when another target has left")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, ORNITHOPTER])
        .hand(P0, &[GUFF, BOLT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(GUFF),
            ME.targets(ORNITHOPTER),
            ME.targets(BEARS),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, ORNITHOPTER),
            Resolve,
            ME.controls(ORNITHOPTER, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
];

const LICH_SCENARIOS: &[Scenario] = &[
    Scenario::new("Vindictive Lich gives each chosen mode a different opponent")
        .seats(3)
        .interaction(&[BOLT])
        .battlefield(P0, &[LICH, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(LICH),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
            Player(P2).life(15),
        ]),
];

const BALROG_SCENARIOS: &[Scenario] = &[
    Scenario::new("The Balrog of Moria exiles itself, then a creature of each opponent")
        .seats(3)
        .interaction(&[MURDER])
        .battlefield(P0, &[BALROG, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[GIANT])
        .actions(&[
            ME.casts(MURDER),
            ME.targets(BALROG),
            Resolve,
            Resolve,
            ME.yes(),
            ME.targets(BEARS),
            ME.targets(GIANT),
            Resolve,
            ME.has(Zone::Exile, BALROG, 1),
            THEM.has(Zone::Exile, BEARS, 1),
            Player(P2).has(Zone::Exile, GIANT, 1),
        ]),
    Scenario::new("The Balrog of Moria left in the graveyard exiles nothing")
        .interaction(&[MURDER])
        .battlefield(P0, &[BALROG, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(MURDER),
            ME.targets(BALROG),
            Resolve,
            Resolve,
            ME.no(),
            THEM.controls(BEARS, 1),
            ME.has(Zone::Graveyard, BALROG, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[
    (LIGHT, LIGHT_SCENARIOS),
    (GUFF, GUFF_SCENARIOS),
    (LICH, LICH_SCENARIOS),
    (BALROG, BALROG_SCENARIOS),
];
