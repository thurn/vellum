//! One spell copied for each permanent it could target, each copy with a target of its own
//! ([CR 707.10d]): which permanents get a copy, what the copies keep of the spell, and the order
//! their controller puts them on the stack in ([CR 405.3]).
//!
//! [CR 707.10d]: https://yawgatog.com/resources/magic-rules/#R70710d
//! [CR 405.3]: https://yawgatog.com/resources/magic-rules/#R4053

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ZADA: &str = names::ZADA_HEDRON_GRINDER;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const PRIEST: &str = names::SOLTARI_PRIEST;
const SOLDIER: &str = "Soldier Token";
const GROWTH: &str = names::BATTLEGROWTH;
const BRUTE: &str = names::BRUTE_STRENGTH;
const SEEDS: &str = names::SEEDS_OF_STRENGTH;
const THUNDER: &str = names::ROLLING_THUNDER;
const RAGE: &str = names::BALDUVIAN_RAGE;
const CHARM: &str = names::FUNERAL_CHARM;
const ALARM: &str = names::RAISE_THE_ALARM;
const BOLT: &str = names::LIGHTNING_BOLT;
const COUNTER: &str = names::COUNTERSPELL;
const VISIT: &str = names::SPIRITUAL_VISIT;
const RAY: &str = names::GLACIAL_RAY;
const OX: &str = names::PILLARFIELD_OX;
const SPIRIT: &str = "Spirit Token";
const PLUS: CounterKind = CounterKind::PlusOne;

const ZADA_COPIES: &[Scenario] = &[
    Scenario::new("Zada copies a spell for each other creature its controller has, in their order")
        .interaction(&[GROWTH, BOLT])
        .battlefield(P0, &[ZADA, BEARS, WOLF, names::FOREST])
        .hand(P0, &[GROWTH])
        // An instant to cast has the opponent asked for priority before each copy resolves.
        .battlefield(P1, &[BEARS, names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(ZADA),
            stack(2),
            Resolve,
            // The copy for the Bears goes on the stack first and so resolves last. The copy
            // left asks no order, and the opponent's creature gets none.
            ME.picks(BEARS),
            stack(3),
            Resolve,
            ME.counters(WOLF, PLUS, 1),
            ME.counters(BEARS, PLUS, 0),
            Resolve,
            ME.counters(BEARS, PLUS, 1),
            ME.counters(ZADA, PLUS, 0),
            Resolve,
            ME.counters(ZADA, PLUS, 1),
            THEM.counters(BEARS, PLUS, 0),
        ]),
    Scenario::new("Zada does not trigger on a spell that targets another creature too")
        .interaction(&[SEEDS])
        .battlefield(P0, &[ZADA, BEARS, names::FOREST, names::PLAINS])
        .hand(P0, &[SEEDS])
        .actions(&[
            ME.casts(SEEDS),
            ME.targets(ZADA),
            ME.targets(ZADA),
            ME.targets(BEARS),
            stack(1),
            Resolve,
            ME.pt(ZADA, 5, 5),
        ]),
    Scenario::new("Zada does not trigger on a spell that targets only another creature")
        .interaction(&[GROWTH])
        .battlefield(P0, &[ZADA, BEARS, names::FOREST])
        .hand(P0, &[GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(BEARS),
            stack(1),
            Resolve,
            ME.counters(BEARS, PLUS, 1),
            ME.counters(ZADA, PLUS, 0),
        ]),
    Scenario::new("a copy of a spell with three targets that are all Zada targets one creature")
        .interaction(&[SEEDS])
        .battlefield(P0, &[ZADA, BEARS, names::FOREST, names::PLAINS])
        .hand(P0, &[SEEDS])
        .actions(&[
            ME.casts(SEEDS),
            ME.targets(ZADA),
            ME.targets(ZADA),
            ME.targets(ZADA),
            stack(2),
            Resolve,
            stack(2),
            Resolve,
            ME.pt(BEARS, 5, 5),
            ME.pt(ZADA, 3, 3),
            Resolve,
            ME.pt(ZADA, 6, 6),
        ]),
    // Creatures created in response could be targeted by the time the ability resolves. They are
    // alike, so the order of their copies is not asked. The Priest has protection from red.
    Scenario::new("Zada copies for creatures that arrived since, not for one with protection")
        .interaction(&[BRUTE, ALARM, PRIEST])
        .battlefield(
            P0,
            &[
                ZADA,
                PRIEST,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[BRUTE, ALARM])
        .actions(&[
            // Zada is the one creature it can target.
            ME.casts(BRUTE),
            stack(2),
            ME.casts(ALARM),
            Resolve,
            ME.controls(SOLDIER, 2),
            Resolve,
            stack(3),
            Resolve,
            Resolve,
            ME.token_pt(SOLDIER, 4, 2),
            ME.pt(PRIEST, 2, 1),
            Resolve,
            ME.pt(ZADA, 6, 4),
        ]),
    // "Target attacking creature gets +X/+0": the tokens that stayed home get no copy.
    Scenario::new("the copies keep X, and tokens the spell could not target get none")
        .interaction(&[RAGE, ALARM])
        .battlefield(
            P0,
            &[
                ZADA,
                BEARS,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[RAGE, ALARM])
        .actions(&[
            ME.casts(ALARM),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ZADA),
            ME.attacks_with(BEARS),
            // The Soldiers are summoning sick, so nothing else can attack.
            ME.casts(RAGE),
            ME.x(2),
            ME.targets(ZADA),
            stack(2),
            Resolve,
            stack(2),
            Resolve,
            ME.pt(BEARS, 4, 2),
            ME.token_pt(SOLDIER, 1, 1),
            Resolve,
            ME.pt(ZADA, 5, 3),
        ]),
    Scenario::new("the copies keep a division of damage")
        .interaction(&[THUNDER])
        .battlefield(
            P0,
            &[
                ZADA,
                BEARS,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[THUNDER])
        .actions(&[
            ME.casts(THUNDER),
            ME.x(3),
            ME.target_count(1),
            ME.targets(ZADA),
            stack(2),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(ZADA, 1),
            Resolve,
            ME.has(Zone::Graveyard, ZADA, 1),
        ]),
    Scenario::new("the copies keep the mode chosen")
        .interaction(&[CHARM])
        .battlefield(P0, &[ZADA, BEARS, names::SWAMP])
        .hand(P0, &[CHARM])
        .actions(&[
            ME.casts(CHARM),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            ME.targets(ZADA),
            stack(2),
            Resolve,
            Resolve,
            ME.pt(BEARS, 4, 1),
            Resolve,
            ME.pt(ZADA, 5, 2),
        ]),
    Scenario::new("Zada copies the spell after she has left the battlefield")
        .interaction(&[GROWTH, BOLT])
        .battlefield(P0, &[ZADA, BEARS, names::FOREST])
        .hand(P0, &[GROWTH])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(ZADA),
            stack(2),
            THEM.casts(BOLT),
            THEM.targets(ZADA),
            Resolve,
            ME.has(Zone::Graveyard, ZADA, 1),
            Resolve,
            Resolve,
            ME.counters(BEARS, PLUS, 1),
        ]),
    Scenario::new("Zada copies a spell that has been countered")
        .interaction(&[GROWTH])
        .battlefield(P0, &[ZADA, BEARS, names::FOREST])
        .hand(P0, &[GROWTH])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(ZADA),
            stack(2),
            THEM.casts(COUNTER),
            // Nobody has anything left to do, so the trigger resolves after the Counterspell.
            Resolve,
            Resolve,
            ME.counters(BEARS, PLUS, 1),
            ME.counters(ZADA, PLUS, 0),
        ]),
    Scenario::new("Zada copies a spell whose only target is that of a card spliced onto it")
        .interaction(&[VISIT, RAY])
        .battlefield(
            P0,
            &[ZADA, BEARS, names::PLAINS, names::MOUNTAIN, names::MOUNTAIN],
        )
        .hand(P0, &[VISIT, RAY])
        .actions(&[
            ME.casts(VISIT),
            ME.picks_up_to(RAY),
            ME.targets(ZADA),
            stack(2),
            Resolve,
            stack(2),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(SPIRIT, 1),
            Resolve,
            ME.controls(SPIRIT, 2),
            ME.controls(ZADA, 1),
        ]),
    // The Ox has 4 toughness, so it dies only if both of the copy's 2 damage are dealt to it.
    Scenario::new("each copy aims the spell's own target and the spliced one at the same creature")
        .interaction(&[RAY, OX])
        .battlefield(
            P0,
            &[
                ZADA,
                OX,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[RAY, RAY])
        .actions(&[
            ME.casts(RAY),
            ME.picks_up_to(RAY),
            ME.targets(ZADA),
            ME.targets(ZADA),
            stack(2),
            Resolve,
            stack(2),
            Resolve,
            ME.has(Zone::Graveyard, OX, 1),
            ME.controls(ZADA, 1),
            Resolve,
            ME.has(Zone::Graveyard, ZADA, 1),
        ]),
];

/// The scenarios of each card, by its name.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(ZADA, ZADA_COPIES)];
