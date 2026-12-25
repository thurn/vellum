//! Convoke ([CR 702.51](https://yawgatog.com/resources/magic-rules/#R70251)) and delve, alone
//! and together.

use crate::{names, props};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

const CHORD: &str = names::CHORD_OF_CALLING;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;

/// Convoke ([CR 702.51a]): "For each colored mana in this spell's total cost, you may tap an
/// untapped creature of that color you control rather than pay that mana. For each generic mana
/// in this spell's total cost, you may tap an untapped creature you control rather than pay that
/// mana." Chord of Calling costs {X}{G}{G}{G}, and its X is chosen before any creature taps
/// ([CR 702.51b]): "The convoke ability isn't an additional or alternative cost and applies only
/// after the total cost of the spell with convoke is determined."
///
/// [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a
/// [CR 702.51b]: https://yawgatog.com/resources/magic-rules/#R70251b
pub const CONVOKE: &[Scenario] = &[
    // The Bears cast this turn taps for convoke all the same: it is tapped by the spell's
    // cost, not by an ability of its own (see CR 302.6).
    Scenario::new("a creature that entered this turn convokes")
        .battlefield(P0, &[names::FOREST; 4])
        .hand(P0, &[BEARS, CHORD])
        .library(P0, &[THOPTER, names::FOREST])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            // Two Forests and the Bears pay {G}{G}{G}, so X is 0 and the Bears is the one
            // creature to tap: both are asked of no one.
            ME.casts(CHORD),
            ME.tapped(BEARS, 1),
            ME.tapped(names::FOREST, 4),
            Resolve,
            ME.picks_up_to(THOPTER),
            ME.controls(THOPTER, 1),
        ]),
    // X is 1: the Bears pays a green symbol, the colorless Ornithopter the generic mana, and
    // the two Forests the other two green symbols. The Watchwolf in the library has mana value
    // 2, so the Ornithopter there is the one creature to find.
    Scenario::new("a green creature pays a green symbol and a colorless one generic mana")
        .battlefield(P0, &[names::FOREST, names::FOREST, BEARS, THOPTER])
        .hand(P0, &[CHORD])
        .library(P0, &[WOLF, THOPTER])
        .actions(&[
            ME.casts(CHORD),
            ME.x(1),
            ME.deciding(DecisionKind::ManaPayment, 2),
            ME.chooses(DecisionKind::ManaPayment, BEARS),
            // The Ornithopter is then the one way left to pay the generic mana.
            ME.tapped(names::FOREST, 2),
            ME.tapped(BEARS, 1),
            ME.tapped(THOPTER, 1),
            Resolve,
            ME.deciding(DecisionKind::ChooseUpTo, 2),
            ME.picks_up_to(THOPTER),
            ME.controls(THOPTER, 2),
            ME.has(Zone::Library, WOLF, 1),
        ]),
    // With no mana at all, three green creatures pay the three green symbols, and the fourth
    // stays untapped: there is nothing left for it to pay.
    Scenario::new("creatures cannot pay more than the total cost")
        .battlefield(P0, &[BEARS, BEARS, WOLF, BEARS])
        .hand(P0, &[CHORD])
        .library(P0, &[THOPTER, names::FOREST])
        .actions(&[
            ME.casts(CHORD),
            ME.x(0),
            ME.chooses(DecisionKind::ManaPayment, WOLF),
            // The last two green symbols: two of the Bears, the one kind of creature left.
            ME.tapped(WOLF, 1),
            ME.tapped(BEARS, 2),
            stack(1),
            Resolve,
            ME.picks_up_to(THOPTER),
            ME.controls(THOPTER, 1),
        ]),
    // Six creatures and no land pay {3}{G}{G}{G}: X may be 3 and no more, and Chord finds the
    // creature of mana value 3.
    Scenario::new(
        "six creatures cast Chord of Calling for 3, which finds a creature of mana value 3",
    )
    .battlefield(P0, &[BEARS, BEARS, BEARS, THOPTER, THOPTER, THOPTER])
    .hand(P0, &[CHORD])
    .library(P0, &[props::FLASH_CREATURE.card, names::FOREST])
    .actions(&[
        ME.casts(CHORD),
        ME.deciding(DecisionKind::X, 4),
        ME.x(3),
        ME.chooses(DecisionKind::ManaPayment, BEARS),
        ME.chooses(DecisionKind::ManaPayment, BEARS),
        ME.chooses(DecisionKind::ManaPayment, BEARS),
        // Then only the Ornithopters are left, each the one answer.
        ME.tapped(BEARS, 3),
        ME.tapped(THOPTER, 3),
        Resolve,
        ME.picks_up_to(props::FLASH_CREATURE.card),
        ME.controls(props::FLASH_CREATURE.card, 1),
    ]),
];

const DELVING_CONVOKER: &str = names::HOGAAK_ARISEN_NECROPOLIS;

/// Cards exiled for delve pay the generic mana, and creatures tapped for convoke pay the
/// two hybrid symbols (see CR 702.66a, CR 702.51a and CR 107.4e).
pub const DELVE_AND_CONVOKE: &[Scenario] =
    &[
        Scenario::new("delve and hybrid convoke cast a spell from its own graveyard")
            .battlefield(P0, &[BEARS, WOLF])
            .graveyard(
                P0,
                &[
                    DELVING_CONVOKER,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .actions(&[
                ME.casts(DELVING_CONVOKER),
                ME.chooses(DecisionKind::ManaPayment, WOLF),
                ME.tapped(BEARS, 1),
                ME.tapped(WOLF, 1),
                ME.has(Zone::Exile, names::SWAMP, 5),
                ME.has(Zone::Graveyard, DELVING_CONVOKER, 0),
                Resolve,
                ME.controls(DELVING_CONVOKER, 1),
            ]),
    ];

const LOXODON: &str = names::VENERATED_LOXODON;

/// Creatures that convoked a spell ([CR 702.51a]): Venerated Loxodon remembers the creatures
/// tapped to pay for its convoke cost across entering the battlefield, puts a +1/+1 counter on
/// each still on the battlefield when its enters trigger resolves, and ignores creatures that
/// were tapped for mana rather than for convoke.
///
/// [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a
pub const CONVOKED: &[Scenario] = &[
    // Two Plains and three creatures pay {4}{W}: all three creatures convoke, and each gets a
    // +1/+1 counter when Venerated Loxodon's enters trigger resolves.
    Scenario::new("each creature that convoked a spell gets a counter")
        .battlefield(P0, &[names::PLAINS, names::PLAINS, BEARS, WOLF, THOPTER])
        .hand(P0, &[LOXODON])
        .actions(&[
            ME.casts(LOXODON),
            ME.chooses(DecisionKind::ManaPayment, WOLF),
            ME.chooses(DecisionKind::ManaPayment, BEARS),
            ME.tapped(WOLF, 1),
            ME.tapped(BEARS, 1),
            ME.tapped(THOPTER, 1),
            ME.tapped(names::PLAINS, 2),
            Resolve,
            Resolve,
            ME.counters(WOLF, CounterKind::PlusOne, 1),
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            ME.counters(THOPTER, CounterKind::PlusOne, 1),
            ME.counters(LOXODON, CounterKind::PlusOne, 0),
        ]),
    // One of the three convoking creatures leaves the battlefield before the enters trigger
    // resolves; only the two still on the battlefield get counters.
    Scenario::new("a convoking creature that left before the trigger resolves gets no counter")
        .battlefield(P0, &[names::PLAINS, names::PLAINS, BEARS, WOLF, THOPTER])
        .battlefield(P1, &[names::ISLAND; 3])
        .hand(P0, &[LOXODON])
        .hand(P1, &[props::REMOVAL.card])
        .actions(&[
            ME.casts(LOXODON),
            ME.chooses(DecisionKind::ManaPayment, WOLF),
            ME.chooses(DecisionKind::ManaPayment, BEARS),
            Resolve,
            ME.passes(),
            THEM.casts(props::REMOVAL.card),
            THEM.targets(THOPTER),
            ME.controls(THOPTER, 0),
            ME.has(Zone::Hand, THOPTER, 1),
            Resolve,
            ME.counters(WOLF, CounterKind::PlusOne, 1),
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            ME.counters(LOXODON, CounterKind::PlusOne, 0),
        ]),
    // Cast with mana alone: no creature convoked it, so none gets a counter.
    Scenario::new("casting with mana alone puts no counters on creatures")
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                BEARS,
            ],
        )
        .hand(P0, &[LOXODON])
        .actions(&[
            ME.casts(LOXODON),
            ME.answers(DecisionKind::ManaPayment, Pick::Done),
            ME.tapped(BEARS, 0),
            ME.tapped(names::PLAINS, 5),
            Resolve,
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 0),
            ME.counters(LOXODON, CounterKind::PlusOne, 0),
        ]),
    // Vizier of the Menagerie: "You can spend mana of any type to cast creature spells." That is
    // only about mana (see CR 609.4b), so none of the five green creatures pays {W}: the Swamp does,
    // and four of them pay {4}.
    Scenario::new("creatures convoke only their colors though mana of any type can be spent")
        .interaction(&[names::VIZIER_OF_THE_MENAGERIE])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::VIZIER_OF_THE_MENAGERIE,
                BEARS,
                BEARS,
                BEARS,
                BEARS,
            ],
        )
        .hand(P0, &[LOXODON])
        .actions(&[
            ME.casts(LOXODON),
            ME.chooses(DecisionKind::ManaPayment, BEARS),
            ME.chooses(DecisionKind::ManaPayment, BEARS),
            ME.chooses(DecisionKind::ManaPayment, BEARS),
            ME.chooses(DecisionKind::ManaPayment, BEARS),
            ME.tapped(BEARS, 4),
            ME.tapped(names::VIZIER_OF_THE_MENAGERIE, 0),
            ME.tapped(names::SWAMP, 1),
            Resolve,
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 1),
        ]),
    // Gold Myr is colorless, so it must tap for {W} mana rather than convoke {4}{W}: it gets
    // no counter even though it was tapped while casting Venerated Loxodon.
    Scenario::new("a creature tapped for mana rather than convoke gets no counter")
        .interaction(&[names::GOLD_MYR])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::GOLD_MYR,
            ],
        )
        .hand(P0, &[LOXODON])
        .actions(&[
            ME.casts(LOXODON),
            ME.tapped(names::GOLD_MYR, 1),
            ME.tapped(names::ISLAND, 4),
            Resolve,
            Resolve,
            ME.counters(names::GOLD_MYR, CounterKind::PlusOne, 0),
            ME.counters(LOXODON, CounterKind::PlusOne, 0),
        ]),
];

const KNIGHT_ERRANT: &str = names::KNIGHT_ERRANT_OF_EOS;

/// "The number of creatures that convoked this creature" ([CR 702.51a]), which bounds the mana
/// value of the cards Knight-Errant of Eos finds. In each, three creatures convoke it and one
/// permanent then leaves, so X is still 3 and the creature card with mana value 3 may be taken.
///
/// [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a
pub const COUNTED: &[Scenario] = &[
    // Its ruling: "It doesn't matter if the creatures that convoked Knight-Errant of Eos are still
    // on the battlefield or not as the enters-the-battlefield ability is resolving. You'll get
    // credit for them when determining the value of X."
    Scenario::new("a creature that convoked a spell and left in response still counts")
        .battlefield(P0, &[names::PLAINS, names::PLAINS, BEARS, WOLF, THOPTER])
        .battlefield(P1, &[names::ISLAND; 3])
        .hand(P0, &[KNIGHT_ERRANT])
        .hand(P1, &[props::REMOVAL.card])
        .library(P0, &[props::FLASH_CREATURE.card, names::PLAINS])
        .actions(&[
            ME.casts(KNIGHT_ERRANT),
            ME.chooses(DecisionKind::ManaPayment, WOLF),
            ME.chooses(DecisionKind::ManaPayment, BEARS),
            ME.tapped(THOPTER, 1),
            THEM.casts(props::REMOVAL.card),
            THEM.targets(THOPTER),
            ME.has(Zone::Hand, THOPTER, 1),
            Resolve,
            ME.controls(KNIGHT_ERRANT, 1),
            Resolve,
            ME.picks_up_to(props::FLASH_CREATURE.card),
            ME.has(Zone::Hand, props::FLASH_CREATURE.card, 1),
        ]),
    // The creature that was convoked leaves before its ability resolves, which uses what was
    // last known of it (see CR 608.2h).
    Scenario::new("a convoked creature that left still knows how many creatures convoked it")
        .battlefield(P0, &[names::PLAINS, names::PLAINS, BEARS, WOLF, THOPTER])
        .battlefield(P1, &[names::ISLAND; 3])
        .hand(P0, &[KNIGHT_ERRANT])
        .hand(P1, &[props::REMOVAL.card])
        .library(P0, &[props::FLASH_CREATURE.card, names::PLAINS])
        .actions(&[
            ME.casts(KNIGHT_ERRANT),
            ME.chooses(DecisionKind::ManaPayment, WOLF),
            ME.chooses(DecisionKind::ManaPayment, BEARS),
            Resolve,
            ME.passes(),
            THEM.casts(props::REMOVAL.card),
            THEM.targets(KNIGHT_ERRANT),
            ME.has(Zone::Hand, KNIGHT_ERRANT, 1),
            Resolve,
            ME.picks_up_to(props::FLASH_CREATURE.card),
            ME.has(Zone::Hand, props::FLASH_CREATURE.card, 1),
        ]),
];
