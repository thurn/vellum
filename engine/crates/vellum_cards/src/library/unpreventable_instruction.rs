//! One instruction whose damage can't be prevented
//! ([CR 615.12](https://yawgatog.com/resources/magic-rules/#R61512)), beside damage that can.

use vellum_engine::Zone;
use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

const RAGE: &str = names::URZAS_RAGE;
const BOLT: &str = names::LIGHTNING_BOLT;
const COUNTER: &str = names::COUNTERSPELL;
const TWINCAST: &str = names::TWINCAST;
const HEALER: &str = names::SAMITE_HEALER;
const FANATIC: &str = names::MOGG_FANATIC;
const PROTECTOR: &str = names::SWOOPING_PROTECTOR;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;

/// Urza's Rage cast with its {8}{R} kicker.
const KICKED: Action = Action::Cast {
    player: P0,
    card: RAGE,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// Thirteen Mountains, enough for a kicked Urza's Rage and Lightning Bolt.
const fn with_mana(name: &'static str) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[MOUNTAIN; 13])
        .hand(P0, &[RAGE])
}

pub const SCENARIOS: &[Scenario] = &[
    // "Existing damage prevention shields won't be reduced by damage that can't be prevented", so
    // the shield is there for the next source, whose damage is not covered by the instruction.
    with_mana("Kicked Urza's Rage passes a shield that then prevents another source's damage")
        .interaction(&[HEALER, BOLT])
        .hand(P0, &[RAGE, BOLT])
        .battlefield(P1, &[HEALER])
        .actions(&[
            KICKED,
            ME.targets_player(THEM),
            ME.passes(),
            THEM.activates(HEALER, 0),
            THEM.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(10),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(8),
        ]),
    with_mana("Damage from Urza's Rage that was not kicked can be prevented")
        .interaction(&[HEALER])
        .battlefield(P1, &[HEALER])
        .actions(&[
            ME.casts(RAGE),
            ME.targets_player(THEM),
            THEM.activates(HEALER, 0),
            THEM.targets_player(THEM),
            Resolve,
            THEM.life(18),
        ]),
    // The shield counter would prevent any other damage (CR 122.1c).
    with_mana("Kicked Urza's Rage kills a creature with a shield counter")
        .permanents(
            P1,
            &[Permanent::new(PROTECTOR).counters(CounterKind::Shield, 1)],
        )
        .actions(&[
            KICKED,
            ME.targets(PROTECTOR),
            Resolve,
            THEM.has(Zone::Graveyard, PROTECTOR, 1),
        ]),
    with_mana("Urza's Rage can't be countered")
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(RAGE),
            ME.targets_player(THEM),
            THEM.casts(COUNTER),
            Resolve,
            THEM.life(17),
        ]),
    // "If all its targets ... are now illegal, the spell or ability doesn't resolve"
    // ([CR 608.2b](https://yawgatog.com/resources/magic-rules/#R6082b)), which is no countering.
    with_mana("Kicked Urza's Rage does nothing once its target has left")
        .interaction(&[FANATIC])
        .battlefield(P1, &[FANATIC])
        .actions(&[
            KICKED,
            ME.targets(FANATIC),
            THEM.activates(FANATIC, 0),
            THEM.targets_player(ME),
            Resolve,
            ME.life(19),
            ME.has(Zone::Graveyard, RAGE, 1),
            THEM.life(20),
        ]),
    // A copy has the decisions made as the spell was cast, "whether it was kicked" among them (see
    // CR 707.10).
    with_mana("A copy of a kicked Urza's Rage deals unpreventable damage too")
        .interaction(&[HEALER, TWINCAST])
        .life(P1, 30)
        .battlefield(
            P0,
            &[
                HEALER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[TWINCAST])
        .actions(&[
            KICKED,
            ME.targets_player(THEM),
            ME.passes(),
            THEM.casts(TWINCAST),
            Resolve,
            THEM.targets_player(ME),
            ME.activates(HEALER, 0),
            ME.targets_player(ME),
            Resolve,
            Resolve,
            ME.life(10),
            Resolve,
            THEM.life(20),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(RAGE, SCENARIOS)];
